import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import LibraryKit
import MacComponents
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The app's test harness: a window on the virtual display over a fake core,
/// or the started bae's own library, which a test drives with events sent to
/// it and reads through the accessibility tree. What the window hosts is the
/// test's choice: one screen (`open`), a window the app sets up its own way
/// (`present`), or the main window with the grid's recorder (`GridWindow`).
@MainActor
class HarnessWindow {
    let window: NSWindow
    /// The window's controller, which lives as long as the window does.
    let controller: NSWindowController
    /// The fake core the window's library is on, or nil for the started bae's
    /// own library.
    let fake: FakeApp?
    /// The open library's menu target.
    let target: MainAppMenuTarget
    /// The count of the work the window's views do.
    let viewWork: ViewWorkCounter
    /// The window's file panels, which each test of a panel reads and which
    /// cancel at once, so that the person's screen shows none.
    let panels: SystemPanel.Asked
    /// The addresses the screen opened, in a window that `open` made or a
    /// grid window over a fake library.
    let openedLinks: OpenedLinks
    let subject: String
    /// Windows the test opened beside this one, which settle with it.
    private let beside: [NSWindow]
    /// What the test asked to put back once the window has closed.
    private var cleanups: [@MainActor () -> Void] = []

    init(
        controller: NSWindowController,
        on fake: FakeApp?,
        target: MainAppMenuTarget,
        viewWork: ViewWorkCounter,
        panels: SystemPanel.Asked,
        openedLinks: OpenedLinks = OpenedLinks(),
        subject: String,
        beside: [NSWindow] = []
    ) {
        guard let window = controller.window else {
            preconditionFailure("a window controller under test has its window")
        }
        self.window = window
        self.controller = controller
        self.fake = fake
        self.target = target
        self.viewWork = viewWork
        self.panels = panels
        self.openedLinks = openedLinks
        self.subject = subject
        self.beside = beside
    }

    /// Closes the window, with the sheets and the picture viewer the test
    /// left open, and lets its views go before the next window opens.
    func close() async {
        await closeSheetsAndViewer()
        let editors = textFieldEditors()
        closeAsTheApp()
        Self.empty(editors)
        for restore in cleanups.reversed() { restore() }
        windowClosed()
        await Self.letViewsGo()
    }

    /// Closes the window and lets its views go, as the app does, which lets a
    /// closed window's controller go (`HostingWindowController`).
    func closeAsTheApp() {
        window.close()
        // The views leave with the content, so that no view of a closed
        // window lays out or reports again.
        window.contentViewController = nil
    }

    /// Runs `restore` once the window has closed, to put back what the test
    /// changed that outlives the window, such as a sort the app keeps in its
    /// preferences.
    func afterwards(_ restore: @escaping @MainActor () -> Void) {
        cleanups.append(restore)
    }

    /// What a use of the harness puts back once its window has closed and
    /// the test's own cleanups have run, before the views go.
    func windowClosed() {}

    /// Closes the sheets, the picture viewer and the document viewer a test
    /// left open.
    func closeSheetsAndViewer() async {
        let uiStore = target.uiStore
        uiStore.dismissAllSheets()
        uiStore.newPlaylistSheet = nil
        uiStore.editPlaylistSheet = nil
        uiStore.closeLightbox()
        uiStore.dismissDocument()
        if let sheet = window.attachedSheet { window.endSheet(sheet) }
    }

    /// The open, close or reset of a library that the window's app runs, in
    /// words a test's failure shows, or nil while it runs none. A window whose
    /// content changes no library runs none.
    var libraryChange: String? { nil }

    /// Returns once the app has settled after the test's last interaction
    /// and `condition` holds (`Wait.untilSettled`). Throws `Wait.Unsettled`
    /// naming `what` when a window takes longer than `seconds`: over one
    /// answer where the app runs on the fake core (`FakeSettling.Limit`). With
    /// no `seconds`, each answer of the fake has `Limit.answerDuration`, and an
    /// app on its own core has 5 s.
    func settled(
        _ what: @autoclosure () -> String = "the app to settle",
        within seconds: Double? = nil,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        guard let fake else {
            try await Wait.untilSettled(
                what(),
                window: window,
                app: RunningApp.host,
                within: seconds ?? 5,
                file: file,
                line: line,
                condition
            )
            return
        }
        let answerLimit =
            seconds.map { Duration.seconds($0) }
            ?? FakeSettling.Limit.answerDuration
        for other in beside {
            try await Wait.untilSettled(
                window: other,
                fake: fake.line,
                within: answerLimit,
                file: file,
                line: line,
                waitForWindow: {
                    try await self.waitForKeys(of: other, before: $0)
                }
            )
        }
        try await Wait.untilSettled(
            what(),
            window: window,
            fake: fake.line,
            within: answerLimit,
            file: file,
            line: line,
            condition,
            waitForWindow: {
                try await self.waitForKeys(of: self.window, before: $0)
            },
            libraryChange: { self.libraryChange }
        )
    }

    /// Returns once the top sheet over `shown`, when it has one, or a layer
    /// over that sheet, such as a popover, takes the keys: a sheet opened
    /// over another sheet takes them from the one below. A sheet takes the
    /// keys only while the app is active, in a key focus scope.
    func waitForKeys(
        of shown: NSWindow,
        before deadline: ContinuousClock.Instant
    ) async throws {
        guard NSApp.isActive else { return }
        var shown = shown
        while let sheet = shown.attachedSheet, sheet.attachedSheet != nil {
            shown = sheet
        }
        guard let sheet = shown.attachedSheet, !takesKeys(sheet) else {
            return
        }
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: nil),
                Wait.Notice(NSWindow.didEndSheetNotification, of: shown),
            ],
            by: deadline
        ) {
            takesKeys(sheet) || shown.attachedSheet !== sheet
        }
    }
}

extension HarnessWindow {
    /// Opens `screen` over a fake core on `handle`, with what the primary
    /// window gives the content it hosts, and runs `body`. `prepare` sets up
    /// the app before the screen first shows, such as the view the screen
    /// opens on. A screen that presents sheets adds `.sheetStack()` or
    /// `.playlistSheets()` itself. The screen's debounced waits run on
    /// `debounceClock`. A screen the app shows in a window of its own, such
    /// as the Storage manager, gives that window's `bridging` and
    /// `configureWindow`, so the window shows the screen's toolbar as the
    /// app's does.
    ///
    /// With `takesKey` false the window never becomes key, for a case that
    /// takes no key focus: AppKit's table drops a press in a window that can
    /// become key and is not, and another process can take the Mac's key focus
    /// at any moment, even during the case's turn.
    static func open<Screen: View, Result>(
        takesKey: Bool = true,
        handle: @autoclosure () throws -> FakeAppHandle,
        prepare: (FakeApp) -> Void = { _ in },
        debounceClock: any Clock<Duration> = ContinuousClock(),
        bridging: NSHostingSceneBridgingOptions = [],
        configureWindow: @MainActor (NSWindow) -> Void = {
            $0.showOnlyWindowButtons()
        },
        screen: @MainActor () -> Screen,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await FakeApp.with(handle: handle(), prepare: prepare) { app in
                try await host(
                    screen,
                    on: app,
                    takesKey: takesKey,
                    debounceClock: debounceClock,
                    bridging: bridging,
                    configureWindow: configureWindow,
                    body
                )
            }
        }
    }

    /// Opens `screen` over `app`, a fake core the test set up and owes its
    /// first answers on, and runs `body`, as `open(handle:prepare:screen:_:)`
    /// does.
    static func open<Screen: View, Result>(
        on app: FakeApp,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        screen: @MainActor () -> Screen,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await host(
                screen,
                on: app,
                debounceClock: debounceClock,
                body
            )
        }
    }

    private static func host<Screen: View, Result>(
        _ screen: @MainActor () -> Screen,
        on app: FakeApp,
        takesKey: Bool = true,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        bridging: NSHostingSceneBridgingOptions = [],
        configureWindow: @MainActor (NSWindow) -> Void = {
            $0.showOnlyWindowButtons()
        },
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        // It counts the views' work, and records no pictures.
        let recorder = MotionRecorder()
        let panels = SystemPanel.Asked()
        let openedLinks = OpenedLinks()
        let content = app.primaryContent(
            MainWindowChrome { screen() }
                .recordingOpenedLinks(in: openedLinks),
            searchFocusRequests: SearchFocusRequests(),
            motionRecorder: recorder,
            filePanels: panels,
            debounceClock: debounceClock
        )
        return try await present(
            content,
            on: app,
            size: CGSize(width: 1_400, height: 900),
            takesKey: takesKey,
            bridging: bridging,
            viewWork: recorder.viewWork,
            panels: panels,
            openedLinks: openedLinks,
            configureWindow: configureWindow,
            body
        )
    }

    /// Shows `content` in a window of `size` and runs `body` once it has
    /// settled. A screen whose window the app sets up in its own way, such as
    /// Settings, gives its content and sets the window up in
    /// `configureWindow`.
    static func present<Content: View, Result>(
        _ content: ModalHosted<Content>,
        on app: FakeApp,
        size: CGSize,
        takesKey: Bool = true,
        sizing: NSHostingSizingOptions = [],
        bridging: NSHostingSceneBridgingOptions = [],
        viewWork: ViewWorkCounter,
        panels: SystemPanel.Asked = SystemPanel.Asked(),
        openedLinks: OpenedLinks = OpenedLinks(),
        subject: String = "the screen's window",
        beside: [NSWindow] = [],
        configureWindow: @MainActor (NSWindow) -> Void = {
            $0.showOnlyWindowButtons()
        },
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        let controller = HostingWindowController(
            content: content,
            contentSize: size,
            sizing: sizing,
            bridging: bridging,
            window: { PointerOutsideWindow.around($0, takesKey: takesKey) },
            configureWindow: configureWindow,
            onClose: {}
        )
        let screen = HarnessWindow(
            controller: controller,
            on: app,
            target: app.service.mainAppMenuTarget,
            viewWork: viewWork,
            panels: panels,
            openedLinks: openedLinks,
            subject: subject,
            beside: beside
        )
        // A window, sheet or layer that becomes key outside a turn fails the
        // case that showed it.
        return try await KeyFocusCheck.reporting {
            do {
                try await show(screen.window)
                try await screen.settled()
                let result = try await body(screen)
                await screen.close()
                return result
            }
            catch {
                await screen.close()
                throw error
            }
        }
    }
}

extension HarnessWindow {
    /// Returns once `shows` holds and the app has each answer it asked for,
    /// handing on the answers the fake core owes one at a time: a wait while a
    /// motion holds the clock, which `settled` cannot end. A count that starts
    /// next therefore counts no work of a load that was under way before it.
    func handingOnAnswers(
        file: StaticString = #filePath,
        line: UInt = #line,
        until shows: @MainActor () throws -> Bool
    ) async throws {
        let answers = try #require(fake, "the window has no fake core").line
        try await Wait.untilAnswered(
            fake: answers,
            file: file,
            line: line,
            shows
        )
    }

    var app: FakeApp {
        guard let fake else {
            preconditionFailure("The window needs a fake core.")
        }
        return fake
    }

    var handle: FakeAppHandle { app.handle }

    /// The open library's session, which keeps what the Library shows.
    var session: LibraryBrowseSession { target.libraryBrowseSession }

    func calls(_ name: String) -> [String] {
        app.line.arguments(ofCalls: name)
    }

    /// The rows that the last recorded `call` told core are on screen.
    func lastRowsOnScreen(_ call: String) throws -> BridgeRowsOnScreen {
        let report = try #require(calls(call).last)
        return try #require(BridgeRowsOnScreen(recorded: report), "\(report)")
    }
}

extension HarnessWindow {
    /// Whether `layer` or a layer over it is the key window.
    private func takesKeys(_ layer: NSWindow) -> Bool {
        var over = layer.childWindows ?? []
        if let sheet = layer.attachedSheet { over.append(sheet) }
        return layer.isKeyWindow || over.contains { takesKeys($0) }
    }
}

extension HarnessWindow {
    /// Returns once the views of a closed window have gone, so that the next
    /// window opens without them.
    private static func letViewsGo() async {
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
}

extension HarnessWindow {
    /// Puts `window` on the virtual display. During a turn that the case
    /// holds for its whole length (`AppHost.foreground`), the window becomes
    /// the key window of the active app. Otherwise it shows in the inactive
    /// app, takes none of the Mac's key focus, and becomes key only in a key
    /// focus scope (`withKeyFocus`). Returns once the accessibility API lists
    /// the window (`Wait.untilListed`).
    static func show(_ window: NSWindow) async throws {
        window.animationBehavior = .none
        try LeasedDisplay.put(window, at: .topLeft)
        guard KeyFocusCheck.turnHeld else {
            window.orderFront(nil)
            try await Wait.untilListed(window)
            return
        }
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: window),
                Wait.Notice(
                    NSApplication.didBecomeActiveNotification,
                    of: NSApp
                ),
            ]
        ) { window.isKeyWindow && NSApp.isActive }
        try await Wait.untilListed(window)
    }
}
