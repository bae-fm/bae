import AppKit
import Testing

@testable import bae

/// The sizes the grid's tests open their window at, in points: a landscape
/// window and a portrait one. The portrait window is as narrow as the app's
/// window may be, `MainWindow.minSize`.
enum GridWindowSize: CaseIterable, CustomTestStringConvertible {
    case landscape
    case portrait

    var size: CGSize {
        switch self {
        case .landscape: CGSize(width: 1_400, height: 900)
        case .portrait:
            CGSize(width: MainWindow.minSize.width, height: 1_150)
        }
    }

    var testDescription: String {
        "\(Int(size.width)) by \(Int(size.height))"
    }
}

/// The one bae the whole bundle runs in: the host app, which started with its
/// services and opened the library the run's fixture wrote, and the virtual
/// display its windows open on.
@MainActor
enum GridHost {
    static var delegate: AppDelegate {
        guard let delegate = NSApp.delegate as? AppDelegate else {
            preconditionFailure("the test host is not bae")
        }
        return delegate
    }

    private static var shotDisplay: ShotDisplay?

    /// The virtual display, added when the first test needs it.
    static func display() async throws -> ShotDisplay {
        if let shotDisplay { return shotDisplay }
        let added = try await ShotDisplay.add(size: ShotDisplay.size)
        shotDisplay = added
        return added
    }

    private static var libraryFailure: String?

    /// The open library's services, once the app has opened it. When it does
    /// not open, the failure says where the app stands and ends with its log,
    /// and every later test fails with it at once.
    static func library() async throws -> MainAppMenuTarget {
        if let libraryFailure { throw LibraryNotOpen(reason: libraryFailure) }
        do {
            try await Wait.until("the app to open its library", within: 30) {
                guard case .home = delegate.screen else { return false }
                return delegate.appService?.mainAppMenuTarget != nil
            }
        }
        catch {
            let log =
                (try? String(
                    contentsOfFile: "/tmp/bae-app-tests/app.log",
                    encoding: .utf8
                )) ?? "no log"
            let environment = ProcessInfo.processInfo.environment
            let home = NSHomeDirectory()
            let found =
                (try? FileManager.default.subpathsOfDirectory(
                    atPath: "/tmp/bae-app-tests/home"
                ))?
                .prefix(40).joined(separator: ", ") ?? "none"
            let reason =
                "\(error); HOME \(environment["HOME"] ?? "unset"), home \(home), BAE_UI_TESTING \(environment["BAE_UI_TESTING"] ?? "unset"), test keyring \(AppRuntime.usesTestKeyring(environment: environment)), files under the test home: \(found); the screen is \(delegate.screen), the load error \(String(describing: delegate.loadError)); the app's log ends:\n\(log.suffix(4_000))"
            libraryFailure = reason
            throw LibraryNotOpen(reason: reason)
        }
        guard let target = delegate.appService?.mainAppMenuTarget else {
            preconditionFailure("the library closed while a test began")
        }
        return target
    }

    struct LibraryNotOpen: Error, CustomStringConvertible {
        let reason: String
        var description: String { reason }
    }

    private static var running = false
    private static var waiting: [CheckedContinuation<Void, Never>] = []

    /// Runs `body` once no other test runs: the tests share the app's stores
    /// and the one recorder the views report to.
    static func alone<Result>(
        _ body: () async throws -> Result
    ) async rethrows -> Result {
        if running {
            await withCheckedContinuation { waiting.append($0) }
        }
        running = true
        defer {
            if waiting.isEmpty {
                running = false
            }
            else {
                waiting.removeFirst().resume()
            }
        }
        return try await body()
    }
}

/// A window of the app's own library, which a grid test drives with events
/// sent to it, and reads from the recorder of the grid's passes
/// (`MotionRecording`): it opens a window on the virtual display, waits for
/// the grid's first rows, and clicks a card where the app's last pass drew
/// it.
@MainActor
final class GridWindow {
    let window: NSWindow
    let recorder: MotionRecorder
    let recording: MotionRecording
    private let controller: MainWindowController
    private let folder: URL
    let target: MainAppMenuTarget
    private var cleanups: [@MainActor () -> Void] = []

    /// Opens a window of `size` with the library in it, runs `body` and
    /// closes the window, with the view state the test touched put back.
    static func open<Result>(
        _ size: GridWindowSize,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            let grid = try await GridWindow(size)
            do {
                try await grid.waitUntilDrawn()
                let result = try await body(grid)
                await grid.close()
                return result
            }
            catch {
                await grid.close()
                throw error
            }
        }
    }

    /// Shows a window of `size` on the virtual display, which the recorder
    /// records.
    private init(_ size: GridWindowSize) async throws {
        let target = try await GridHost.library()
        let display = try await GridHost.display()
        let area = try display.visibleFrame()
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let recorder = try MotionRecorder(folder: folder)
        // The views report to the recorder from their first frame.
        MotionRecorder.current = recorder
        let delegate = GridHost.delegate
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { [unowned delegate] in
                delegate.appService?.mainAppMenuTarget
            },
            onClose: {}
        )
        guard let window = controller.window else {
            preconditionFailure("the primary window controller has its window")
        }
        window.setFrame(
            CGRect(
                x: area.minX,
                y: area.maxY - size.size.height,
                width: size.size.width,
                height: size.size.height
            ),
            display: false
        )
        // Only this window's grid reports its passes.
        recorder.window = window
        controller.showWindow(nil)
        recorder.record(window)
        self.target = target
        self.folder = folder
        self.recorder = recorder
        self.recording = MotionRecording(recorder: recorder)
        self.controller = controller
        self.window = window
    }

    /// Returns once the window's recording runs and the grid shows its first
    /// rows.
    private func waitUntilDrawn() async throws {
        let recorder = recorder
        try await Wait.until("the window's recording to start", within: 20) {
            recorder.isRecording || recorder.failure != nil
        }
        if let failure = recorder.failure {
            throw RecordingFailed(reason: failure)
        }
        try await recording.waitFor(.gridReady, within: 20)
        // The grid shows its first rows before the albums arrive: wait for
        // the cards of two rows.
        try await Wait.until("the grid to draw two rows of cards", within: 20) {
            recording.cardRows().count >= 2
        }
        // A grid whose rows were ready when it first laid out keeps an album
        // on top a ring's reach below the start; a test starts as a grid does
        // whose rows arrive after its first layout.
        session.albumGrid.viewport.resetScrollForTesting()
        do {
            try await Wait.until("the grid to rest at its start", within: 5) {
                let last = recording.passes().last
                return last?.offset == 0 && last?.anchor == ""
                    && last?.motion == false
            }
        }
        catch {
            let last = recording.passes().last
            throw GridNotAtItsStart(
                cause: "\(error)",
                offset: last?.offset,
                anchor: last?.anchor,
                motion: last?.motion,
                passes: recording.passes().count
            )
        }
    }

    struct GridNotAtItsStart: Error, CustomStringConvertible {
        let cause: String
        let offset: Double?
        let anchor: String?
        let motion: Bool?
        let passes: Int

        var description: String {
            "\(cause); the last of \(passes) passes: offset \(String(describing: offset)), anchor \(String(describing: anchor)), motion \(String(describing: motion))"
        }
    }

    struct RecordingFailed: Error, CustomStringConvertible {
        let reason: String
        var description: String { "the window is not recorded: \(reason)" }
    }

    /// Runs `restore` once the window has closed, to put back what the test
    /// changed that the session keeps.
    func afterwards(_ restore: @escaping @MainActor () -> Void) {
        cleanups.append(restore)
    }

    private func close() async {
        await recorder.stop()
        window.close()
        // The views leave with the content, so that no grid of a closed
        // window lays out or reports again.
        window.contentViewController = nil
        MotionRecorder.current = nil
        try? FileManager.default.removeItem(at: folder)
        for restore in cleanups.reversed() { restore() }
        let uiStore = target.uiStore
        let session = target.libraryBrowseSession
        uiStore.selectAlbum(nil)
        uiStore.setSidePanePresented(false)
        uiStore.navigateToLibraryRoot()
        session.albumSelection.clear()
        if session.albumGrouping.byArtist {
            session.setGroupAlbumsByArtist(false)
        }
        session.resetAlbumGridForTesting()
        // The views of the closed window go before the next window opens.
        try? await Wait.nextIdle(
            before: ContinuousClock.now.advanced(by: .seconds(5)),
            file: #filePath,
            line: #line
        )
    }

    // MARK: Library

    var session: LibraryBrowseSession { target.libraryBrowseSession }
}
