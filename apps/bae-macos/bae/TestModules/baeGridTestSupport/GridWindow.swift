import AppKit
import FakeCore
import LibraryScreen
import MacServices
import SwiftUI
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

/// What a grid test's window hosts.
enum GridWindowContent {
    /// The app's main window: the title bar, the sidebar, the Library and its
    /// panes, for a test that reads or drives more of the window than the
    /// Library.
    case mainWindow
    /// `mainWindow` while the system reduces motion.
    case reducedMotionMainWindow
    /// The primary window over a test's session, including the File menu's
    /// library commands and the screens the session shows as it changes.
    case primaryWindow(AppDelegate)
    /// The Library alone (`LibraryOnly`): the album grid with its heading
    /// and the app's album detail, for a test that reads only the grid's own
    /// facts. It needs a fake core.
    case library
    /// `library` while the system reduces motion.
    case reducedMotionLibrary
}

/// What a grid window's screen asks of the system, which the test reads in
/// place of the person's Mac answering.
@MainActor
private struct GridSystemRequests {
    let panels = SystemPanel.Asked()
    let openedLinks = OpenedLinks()
}

/// The session whose content a grid test hosts.
@MainActor
private enum GridWindowSession {
    /// A test's own window can become key unless `takesKey` is false
    /// (`HarnessWindow.open`).
    case fake(FakeApp, GridWindowContent, takesKey: Bool = true)
    case smoke(AppDelegate)

    var fake: FakeApp? {
        switch self {
        case .fake(let app, _, _): app
        case .smoke: nil
        }
    }

    /// The delegate whose primary window the test hosts; nil for a window
    /// that shows one library throughout.
    var delegate: AppDelegate? {
        switch self {
        case .fake(_, .primaryWindow(let delegate), _), .smoke(let delegate):
            delegate
        case .fake(_, .mainWindow, _), .fake(_, .reducedMotionMainWindow, _),
            .fake(_, .library, _), .fake(_, .reducedMotionLibrary, _):
            nil
        }
    }

    /// `content`, which reduces motion in a reduced-motion window: in its
    /// own tree and in each part that the main window hosts apart from it.
    @ViewBuilder
    private func withMotionSetting(_ content: some View) -> some View {
        switch self {
        case .fake(_, .reducedMotionMainWindow, _),
            .fake(_, .reducedMotionLibrary, _):
            content.layerEnvironment { $0.reducingMotion(true) }
        case .fake, .smoke:
            content
        }
    }

    func controller(
        size: GridWindowSize,
        layoutDirection: LayoutDirection,
        recorder: MotionRecorder,
        requests: GridSystemRequests,
        debounceClock: any Clock<Duration>
    ) -> HostingWindowController {
        switch self {
        case .fake(let app, .mainWindow, let takesKey),
            .fake(let app, .reducedMotionMainWindow, let takesKey):
            return app.mainWindow(
                takesKey: takesKey,
                content: withMotionSetting(MacMainWindowContainer())
                    .recordingOpenedLinks(in: requests.openedLinks),
                layoutDirection: layoutDirection,
                motionRecorder: recorder,
                filePanels: requests.panels,
                debounceClock: debounceClock
            )
        case .fake(let app, .library, let takesKey),
            .fake(let app, .reducedMotionLibrary, let takesKey):
            return HostingWindowController(
                content: app.primaryContent(
                    MainWindowChrome { withMotionSetting(LibraryOnly()) }
                        .recordingOpenedLinks(in: requests.openedLinks),
                    searchFocusRequests: SearchFocusRequests(),
                    layoutDirection: layoutDirection,
                    motionRecorder: recorder,
                    filePanels: requests.panels,
                    debounceClock: debounceClock
                ),
                contentSize: size.size,
                sizing: [],
                bridging: [],
                window: {
                    PointerOutsideWindow.around($0, takesKey: takesKey)
                },
                configureWindow: { $0.showOnlyWindowButtons() },
                onClose: {}
            )
        case .fake(_, .primaryWindow(let delegate), let takesKey):
            // The app makes its own primary window, which takes the key focus.
            precondition(takesKey, "the app's primary window can become key")
            return PrimaryWindow.controller(
                over: delegate,
                recorder: recorder,
                panels: requests.panels
            )
        case .smoke(let delegate):
            return PrimaryWindow.controller(
                over: delegate,
                recorder: recorder,
                panels: requests.panels
            )
        }
    }
}

/// The Library as the main window shows it, with no other part of the
/// window. As in the main window, the Library shows only while its section
/// is active, so that the grid's views are first made once the window has
/// its size.
private struct LibraryOnly: View {
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        if uiStore.activeSection == .library {
            LibraryView()
        }
    }
}

/// The harness over the album grid, in the app's main window or in the
/// Library alone (`GridWindowContent`), of the app's own library or of a library on a fake
/// core, with the recorder of the grid's passes (`MotionRecording`): it opens
/// the window, waits for the grid's first rows, and clicks a card where the
/// app's last pass drew it.
@MainActor
final class GridWindow: HarnessWindow {
    let recorder: MotionRecorder
    let recording: MotionRecording
    private let delegate: AppDelegate?

    override var libraryChange: String? { delegate?.libraryChange }

    /// Shows a window of `size` that hosts `content` on the virtual display,
    /// whose pictures the recorder takes when `pictures` asks for them.
    private init(
        _ size: GridWindowSize,
        session windowSession: GridWindowSession,
        layoutDirection: LayoutDirection,
        debounceClock: any Clock<Duration>,
        pictures: Bool
    ) async throws {
        let target: MainAppMenuTarget
        let fake = windowSession.fake
        if let fake {
            target = fake.service.mainAppMenuTarget
        }
        else {
            target = try await GridHost.library()
        }
        let area = try LeasedDisplay.area()
        let recorder = MotionRecorder()
        // The window starts on the Import section, so that the grid's views
        // are first made once the window has its size: a grid made at the
        // window's first size keeps an album on top as a person's scroll
        // does.
        target.uiStore.navigateToImport()
        let requests = GridSystemRequests()
        let controller = windowSession.controller(
            size: size,
            layoutDirection: layoutDirection,
            recorder: recorder,
            requests: requests,
            debounceClock: debounceClock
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
        // grid's passes would catch half done (`show`).
        do {
            try await HarnessWindow.show(window)
        }
        catch {
            window.close()
            window.contentViewController = nil
            if fake == nil { target.uiStore.navigateToLibraryRoot() }
            throw error
        }
        if pictures { recorder.record(window) }
        self.delegate = windowSession.delegate
        self.recorder = recorder
        self.recording = MotionRecording(recorder: recorder)
        super
            .init(
                controller: controller,
                on: fake,
                target: target,
                viewWork: recorder.viewWork,
                panels: requests.panels,
                openedLinks: requests.openedLinks,
                subject: "the grid's window"
            )
    }

    /// A grid test focuses a sheet itself when it needs the sheet's keys
    /// (`focus`), so the wait for the app to settle asks for none.
    override func waitForKeys(
        of _: NSWindow,
        before _: ContinuousClock.Instant
    ) async throws {}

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
            "the grid to draw \(minimumCardRows) card rows; \(drawnState())",
            within: 20
        ) {
            uiStore.activeSection == .library
                && recording.cardRows().count >= minimumCardRows
        }
    }

    /// What the window and the grid's last pass show, for a failed wait on
    /// the grid's first rows: the window's frame and its screen's free area,
    /// the section, and the last pass's visible area, scroll and slots.
    private func drawnState() -> String {
        let screen = window.screen.map { "\($0.visibleFrame)" } ?? "none"
        let passes = recording.passes()
        let section = "\(target.uiStore.activeSection)"
        let head =
            "the window's frame is \(window.frame) on a screen whose free area is \(screen), the section is \(section), "
        guard let pass = passes.last else {
            return head + "and the grid ran no pass"
        }
        let albums = pass.slots.filter { $0.key.hasPrefix("album(") }
        let inView = albums.values.filter { pass.visible.contains($0) }
        return head
            + "the last of \(passes.count) passes sees \(pass.visible) at offset \(pass.offset) of content \(pass.content) and draws \(albums.count) cards, \(inView.count) wholly in view, \(recorder.titles.count) titled, and \(recording.cardRows().count) card rows"
    }

    struct RecordingFailed: Error, CustomStringConvertible {
        let reason: String
        var description: String { "the window is not recorded: \(reason)" }
    }

    override func close() async {
        await recorder.stop()
        await super.close()
    }

    /// Closes the sheets and the picture viewer a test left open: the session
    /// keeps them, and the next window would show them.
    override func closeSheetsAndViewer() async {
        let uiStore = target.uiStore
        uiStore.dismissAllSheets()
        uiStore.newPlaylistSheet = nil
        uiStore.editPlaylistSheet = nil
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

    /// On the started bae's own library, puts back the view state that its session keeps. A fake core's app is the test's own and goes with it,
    /// and putting its state back would start reads that nothing answers.
    override func windowClosed() {
        guard fake == nil else { return }
        let uiStore = target.uiStore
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
}

extension GridWindow {
    /// Opens a window of `size` that hosts `content`, runs `body` and closes
    /// the window, with the view state the test touched put back. The
    /// library is the started bae's own, or the one `fake` shows, whose
    /// answers the test's waits hand on. With `pictures`, the recorder also
    /// takes pictures of the window, which a test that reads the window's
    /// pixels needs and every other test runs without: it keeps the newest,
    /// and each one of a stretch (`MotionRecording.stretch(_:)`).
    static func open<Result>(
        _ size: GridWindowSize,
        hosting content: GridWindowContent = .mainWindow,
        on fake: FakeApp,
        layoutDirection: LayoutDirection = .leftToRight,
        minimumCardRows: Int = 2,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await withWindow(
                size,
                session: .fake(fake, content),
                layoutDirection: layoutDirection,
                minimumCardRows: minimumCardRows,
                debounceClock: debounceClock,
                pictures: pictures,
                body
            )
        }
    }

    /// Opens the primary window over the library the smoke host opened.
    static func openSmoke<Result>(
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await withWindow(
                .landscape,
                session: .smoke(AppHost.delegate),
                pictures: false,
                body
            )
        }
    }

    /// Runs a grid test with a fresh fake library and window.
    static func openFake<Result>(
        _ size: GridWindowSize,
        hosting content: GridWindowContent = .mainWindow,
        layoutDirection: LayoutDirection = .leftToRight,
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await openFake(
            size,
            hosting: content,
            layoutDirection: layoutDirection,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums
            ),
            pictures: pictures,
            body
        )
    }

    /// `openFake` over the library `handle` answers for. `takesKey` is the
    /// window's (`HarnessWindow.open`).
    static func openFake<Result>(
        _ size: GridWindowSize,
        takesKey: Bool = true,
        hosting content: GridWindowContent = .mainWindow,
        layoutDirection: LayoutDirection = .leftToRight,
        handle: @autoclosure () throws -> FakeAppHandle,
        minimumCardRows: Int = 2,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await FakeApp.with(handle: handle()) { app in
                try await withWindow(
                    size,
                    session: .fake(app, content, takesKey: takesKey),
                    layoutDirection: layoutDirection,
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
        session windowSession: GridWindowSession,
        layoutDirection: LayoutDirection = .leftToRight,
        minimumCardRows: Int = 2,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        pictures: Bool,
        _ body: (GridWindow) async throws -> Result
    ) async throws -> Result {
        // A window, sheet or layer that becomes key outside a turn fails the
        // case that showed it.
        try await KeyFocusCheck.reporting {
            let grid = try await GridWindow(
                size,
                session: windowSession,
                layoutDirection: layoutDirection,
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
}

extension LibraryBrowseSession {
    /// Forgets what the album grid kept, as a session that has not shown
    /// the library does: a grid test starts each window from there.
    func startGridFromNothing() {
        albumGrid = AlbumGridState()
    }
}
