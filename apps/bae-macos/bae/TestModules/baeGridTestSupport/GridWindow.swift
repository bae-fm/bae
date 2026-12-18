import AppKit
import FakeCore
import Testing

@testable import AlbumGrid
@testable import BaeKitViews
@testable import LibraryKit
@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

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

/// A window of the app's own library, or of a library on a fake core, which a
/// grid test drives with events sent to it, and reads from the recorder of the grid's passes
/// (`MotionRecording`): it opens a window on the virtual display, waits for
/// the grid's first rows, and clicks a card where the app's last pass drew
/// it.
@MainActor
final class GridWindow {
    let window: NSWindow
    let recorder: MotionRecorder
    let recording: MotionRecording
    /// The window's file panels, which each test of a panel reads and which
    /// cancel at once, so that the person's screen shows none.
    let panels: SystemPanel.Asked
    private let controller: HostingWindowController
    private let folder: URL
    let target: MainAppMenuTarget
    /// The fake core the window's library is on, or nil for the started bae's
    /// own library.
    let fake: FakeApp?
    private var cleanups: [@MainActor () -> Void] = []

    var handle: FakeAppHandle {
        guard let fake else {
            preconditionFailure("The window needs a fake core.")
        }
        return fake.handle
    }

    func calls(_ name: String) -> [String] {
        handle.line.calls.all.filter { $0.name == name }.map(\.arguments)
    }

    /// Shows a window of `size` on the virtual display, whose pictures the
    /// recorder records when `pictures` asks for them.
    private init(
        _ size: GridWindowSize,
        on fake: FakeApp?,
        debounceClock: any Clock<Duration>,
        pictures: Bool
    ) async throws {
        let target: MainAppMenuTarget
        if let fake {
            target = fake.service.mainAppMenuTarget
        }
        else {
            target = try await GridHost.library()
        }
        let display = try await GridHost.display()
        let area = try display.visibleFrame()
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let recorder = try MotionRecorder(folder: folder)
        // The window starts on the Import section, so that the grid's views
        // are first made once the window has its size: a grid made at the
        // window's first size keeps an album on top as a person's scroll
        // does.
        target.uiStore.navigateToImport()
        let panels = SystemPanel.Asked()
        let controller: HostingWindowController
        if let fake {
            controller = fake.mainWindow(
                motionRecorder: recorder,
                filePanels: panels,
                debounceClock: debounceClock
            )
        }
        else {
            let delegate = AppHost.delegate
            controller = MainWindowController(
                appDelegate: delegate,
                library: { [unowned delegate] in
                    delegate.appService?.mainAppMenuTarget
                },
                // The views report to the recorder from their first frame.
                motionRecorder: recorder,
                filePanels: panels,
                onClose: {}
            )
        }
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
        if pictures { recorder.record(window) }
        self.target = target
        self.fake = fake
        self.folder = folder
        self.recorder = recorder
        self.panels = panels
        self.recording = MotionRecording(recorder: recorder)
        self.controller = controller
        self.window = window
    }

    /// Returns once the window's recording runs, when the test asked for its
    /// pictures, and the grid shows its first rows.
    private func waitUntilDrawn(
        minimumCardRows: Int,
        pictures: Bool
    ) async throws {
        let recorder = recorder
        if pictures {
            try await Wait.until(
                "the window's recording to start",
                within: 20
            ) {
                recorder.isRecording || recorder.failure != nil
            }
        }
        if let failure = recorder.failure {
            throw RecordingFailed(reason: failure)
        }
        // The library is built from a state that holds nothing, at the
        // window's size, as a grid that starts with it.
        let uiStore = target.uiStore
        session.startGridFromNothing()
        uiStore.navigateToLibraryRoot()
        try await settled(
            "the grid to draw \(minimumCardRows) card rows",
            within: 20
        ) {
            uiStore.activeSection == .library
                && recording.cardRows().count >= minimumCardRows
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
        await Self.putBack(target, restoring: fake == nil)
    }

    /// Closes the sheets and the picture viewer a test left open: the session
    /// keeps them, and the next window would show them.
    private func closeSheetsAndViewer() async {
        let uiStore = target.uiStore
        uiStore.dismissAllSheets()
        uiStore.newPlaylistSheet = nil
        uiStore.closeLightbox()
        do {
            try await Wait.until(
                "the window's sheet to close",
                within: 5,
                notices: [
                    Wait.Notice(NSWindow.didEndSheetNotification, of: window)
                ]
            ) {
                window.attachedSheet == nil
            }
        }
        catch {
            Issue.record(error, "the window's sheet did not close within 5 s")
        }
    }

    /// Puts back what a test touched of the app's view state that the
    /// session keeps, and waits for the views of the closed window to go
    /// before the next window opens. A fake core's app is the test's own and
    /// goes with it, so `restoring` is false there: putting its state back
    /// would start reads that nothing answers.
    static func putBack(
        _ target: MainAppMenuTarget,
        restoring: Bool = true
    ) async {
        if restoring {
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
        }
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

    // MARK: Library

    var session: LibraryBrowseSession { target.libraryBrowseSession }
}

extension GridWindow {
    /// Opens a window of `size` with the library in it, runs `body` and
    /// closes the window, with the view state the test touched put back. The
    /// library is the started bae's own, or the one `fake` shows, whose
    /// answers the test's waits hand on. With `pictures`, the recorder also
    /// keeps a picture of the window for every display frame that changes
    /// it, which a test that reads the window's pixels needs and every other
    /// test runs without.
    static func open<Result>(
        _ size: GridWindowSize,
        on fake: FakeApp? = nil,
        minimumCardRows: Int = 2,
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.inForeground {
            try await withWindow(
                size,
                on: fake,
                minimumCardRows: minimumCardRows,
                pictures: pictures,
                body
            )
        }
    }

    /// Runs a grid test with a fresh fake library and window.
    static func openFake<Result>(
        _ size: GridWindowSize,
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await openFake(
            size,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums
            ),
            pictures: pictures,
            body
        )
    }

    static func openFake<Result>(
        _ size: GridWindowSize,
        handle: @autoclosure () throws -> FakeAppHandle,
        minimumCardRows: Int = 2,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.inForeground {
            try await FakeApp.with(handle: handle()) { app in
                try await withWindow(
                    size,
                    on: app,
                    minimumCardRows: minimumCardRows,
                    debounceClock: debounceClock,
                    pictures: pictures,
                    body
                )
            }
        }
    }

    /// Runs the window's test with the grid recorder reserved by the caller.
    private static func withWindow<Result>(
        _ size: GridWindowSize,
        on fake: FakeApp?,
        minimumCardRows: Int = 2,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        pictures: Bool,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        let grid = try await GridWindow(
            size,
            on: fake,
            debounceClock: debounceClock,
            pictures: pictures
        )
        do {
            try await grid.waitUntilDrawn(
                minimumCardRows: minimumCardRows,
                pictures: pictures
            )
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

extension LibraryBrowseSession {
    /// Forgets what the album grid kept, as a session that has not shown
    /// the library does: a grid test starts each window from there.
    func startGridFromNothing() {
        albumGrid = AlbumGridState()
    }
}
