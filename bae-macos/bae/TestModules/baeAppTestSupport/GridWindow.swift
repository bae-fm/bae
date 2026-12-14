import AppKit
import Testing

@testable import AlbumGrid
@testable import LibraryKit
@testable import MacComponents
@testable import ShotsHarness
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

    /// Whether the app has opened its library and started its services.
    static var libraryIsOpen: Bool {
        guard case .home = delegate.screen else { return false }
        return delegate.appService?.mainAppMenuTarget != nil
    }

    private static var libraryFailure: String?

    /// The open library's menu target, once the app has opened it.
    static func library() async throws -> MainAppMenuTarget {
        try await service().mainAppMenuTarget
    }

    /// The app's service over the open library, once the app has opened it.
    /// When it does not open, the failure says where the app stands and ends
    /// with its log, and every later test fails with it at once.
    static func service() async throws -> AppService {
        if let libraryFailure { throw LibraryNotOpen(reason: libraryFailure) }
        do {
            try await Wait.until("the app to open its library", within: 30) {
                libraryIsOpen
            }
        }
        catch {
            let reason =
                "\(error); the screen is \(delegate.screen), the load error \(String(describing: delegate.loadError)); the app's log ends:\n\(GridWindow.appLogEnd(4_000))"
            libraryFailure = reason
            throw LibraryNotOpen(reason: reason)
        }
        guard let service = delegate.appService else {
            preconditionFailure("the library closed while a test began")
        }
        return service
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
        let delegate = GridHost.delegate
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { [unowned delegate] in
                delegate.appService?.mainAppMenuTarget
            },
            // The views report to the recorder from their first frame.
            motionRecorder: recorder,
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
        // The window shows at once, with no zoom, which the recording and the
        // grid's passes would catch half done.
        window.animationBehavior = .none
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
        try await settled("the grid to draw two rows of cards", within: 20) {
            recording.cardRows().count >= 2
        }
        // The window took its size after the grid's first layout, which keeps
        // an album on top as a person's scroll does. The library is built
        // again from a state that holds nothing, at the window's size, as a
        // grid that starts with it.
        let uiStore = target.uiStore
        uiStore.navigateToImport()
        try await settled("the Import section to show") {
            uiStore.activeSection == .importing
        }
        session.startGridFromNothing()
        uiStore.navigateToLibraryRoot()
        try await settled("the grid to draw two rows of cards", within: 20) {
            uiStore.activeSection == .library && recording.cardRows().count >= 2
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
        await closeSheetsAndViewer()
        window.close()
        // The views leave with the content, so that no grid of a closed
        // window lays out or reports again.
        window.contentViewController = nil
        do {
            try FileManager.default.removeItem(at: folder)
        }
        catch {
            Issue.record(error, "the recording's folder was not removed")
        }
        for restore in cleanups.reversed() { restore() }
        await Self.putBack(target)
    }

    /// Closes the sheets and the picture viewer a test left open: the session
    /// keeps them, and the next window would show them.
    private func closeSheetsAndViewer() async {
        let uiStore = target.uiStore
        uiStore.dismissAllSheets()
        uiStore.newPlaylistSheet = nil
        uiStore.closeLightbox()
        do {
            try await Wait.until("the window's sheet to close", within: 5) {
                window.attachedSheet == nil
            }
        }
        catch {
            Issue.record(error, "the window's sheet did not close within 5 s")
        }
    }

    /// Puts back what a test touched of the app's view state that the
    /// session keeps, and waits for the views of the closed window to go
    /// before the next window opens.
    static func putBack(_ target: MainAppMenuTarget) async {
        let uiStore = target.uiStore
        let session = target.libraryBrowseSession
        uiStore.selectAlbum(nil)
        uiStore.setSidePanePresented(false)
        uiStore.navigateToLibraryRoot()
        // The albums view, with no page open over it.
        uiStore.setLibraryBrowserMode(.albums)
        session.albumSelection.clear()
        if session.albumGrouping.byArtist {
            session.setGroupAlbumsByArtist(false)
        }
        session.startGridFromNothing()
        // The views of the closed window go before the next window opens.
        do {
            try await Wait.nextIdle(
                before: ContinuousClock.now.advanced(by: .seconds(5)),
                file: #filePath,
                line: #line
            )
        }
        catch {
            Issue.record(
                error,
                "the closed window's views did not go within 5 s"
            )
        }
    }

    /// The last `count` characters of the log the app writes for the run.
    static func appLogEnd(_ count: Int) -> String {
        do {
            return String(
                try String(
                    contentsOfFile: "/tmp/bae-app-tests/app.log",
                    encoding: .utf8
                )
                .suffix(count)
            )
        }
        catch {
            return "no log: \(error)"
        }
    }

    // MARK: Library

    var session: LibraryBrowseSession { target.libraryBrowseSession }
}

extension LibraryBrowseSession {
    /// Forgets what the album grid kept, as a session that has not shown
    /// the library does: a grid test starts each window from there.
    func startGridFromNothing() {
        albumGrid = AlbumGridState()
    }
}
