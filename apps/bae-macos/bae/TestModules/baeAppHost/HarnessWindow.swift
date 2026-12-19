import AppKit
import BaeKit
import BaeKitViews
import Combine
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
    private let controller: NSWindowController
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
    let subject: String
    /// Windows the test opened beside this one, which settle with it.
    private let beside: [NSWindow]
    /// What the test asked to put back once the window has closed.
    private var cleanups: [@MainActor () -> Void] = []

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
        app.line.calls.all.filter { $0.name == name }.map(\.arguments)
    }

    init(
        controller: NSWindowController,
        on fake: FakeApp?,
        target: MainAppMenuTarget,
        viewWork: ViewWorkCounter,
        panels: SystemPanel.Asked,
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
        self.subject = subject
        self.beside = beside
    }

    /// Opens `screen` over a fake core on `handle`, with what the primary
    /// window gives the content it hosts, and runs `body`. `prepare` sets up
    /// the app before the screen first shows, such as the view the screen
    /// opens on. A screen that presents sheets adds `.sheetStack()` or
    /// `.newPlaylistSheet()` itself. The screen's debounced waits run on
    /// `debounceClock`.
    static func open<Screen: View, Result>(
        handle: @autoclosure () throws -> FakeAppHandle,
        prepare: (FakeApp) -> Void = { _ in },
        debounceClock: any Clock<Duration> = ContinuousClock(),
        screen: @MainActor () -> Screen,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await FakeApp.with(handle: handle(), prepare: prepare) { app in
                try await host(
                    screen,
                    on: app,
                    debounceClock: debounceClock,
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
        screen: @MainActor () -> Screen,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            try await host(screen, on: app, body)
        }
    }

    private static func host<Screen: View, Result>(
        _ screen: @MainActor () -> Screen,
        on app: FakeApp,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        // It counts the views' work, and records no pictures.
        let temporary = try TemporaryRecorder()
        defer { temporary.removeFolder() }
        let panels = SystemPanel.Asked()
        let content = app.primaryContent(
            MainWindowChrome { screen() },
            searchFocusRequests: PassthroughSubject(),
            motionRecorder: temporary.recorder,
            filePanels: panels,
            debounceClock: debounceClock
        )
        return try await present(
            content,
            on: app,
            size: CGSize(width: 1_400, height: 900),
            viewWork: temporary.recorder.viewWork,
            panels: panels,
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
        sizing: NSHostingSizingOptions = [],
        viewWork: ViewWorkCounter,
        panels: SystemPanel.Asked = SystemPanel.Asked(),
        subject: String = "the screen's window",
        beside: [NSWindow] = [],
        configureWindow: (NSWindow) -> Void = { $0.showOnlyWindowButtons() },
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        let controller = HostingWindowController(
            content: content,
            contentSize: size,
            sizing: sizing,
            bridging: [],
            configureWindow: configureWindow,
            onClose: {}
        )
        let screen = HarnessWindow(
            controller: controller,
            on: app,
            target: app.service.mainAppMenuTarget,
            viewWork: viewWork,
            panels: panels,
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

    /// Closes the window, with the sheets and the picture viewer the test
    /// left open, and lets its views go before the next window opens.
    func close() async {
        await closeSheetsAndViewer()
        let editors = textFieldEditors()
        window.close()
        // The views leave with the content, so that no view of a closed
        // window lays out or reports again.
        window.contentViewController = nil
        Self.empty(editors)
        for restore in cleanups.reversed() { restore() }
        windowClosed()
        await Self.letViewsGo()
    }

    /// Runs `body` with the window, or `sheet` while one is attached to it,
    /// as the key window of the active app, and returns what `body` returns.
    /// Typed keys, the main menu's commands, a sheet's life, an open menu's
    /// life and a step whose behavior or budget differs in the inactive app
    /// go in such a scope; clicks, scrolls, reads and counts that behave the
    /// same in the inactive app stay outside it.
    ///
    /// When the case holds no turn, the scope takes the Mac's foreground
    /// turn first, and as it leaves, it hands the key focus to the app in
    /// front before the turn, gives the turn back, and waits until the window
    /// has drawn again as an inactive app's, so that a count after the scope
    /// starts from a settled window. A layer's panel closes inside the scope. Inside a
    /// turn the case already holds, it only makes the window key. A count
    /// runs whole inside one scope or whole outside every scope:
    /// `CountedInteraction` fails a count during which bae's activation
    /// changes.
    ///
    /// Each take waits in the Mac's queue for the turns of other runs. Making
    /// the window key took 0.01 to 0.14 s on an idle Mac and 0.44 s (median)
    /// on a loaded one, and handing the key focus back took 0.01 to 0.05 s
    /// and 0.37 s, before the window's redraw settles. Two steps that need
    /// the key focus with less than that between them go in one scope.
    func withKeyFocus<Result>(
        _ sheet: NSWindow? = nil,
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await KeyFocusScope.run(
            window,
            key: sheet,
            settle: {
                try await settled("the window to draw as an inactive app's") {
                    !window.isKeyWindow
                }
            },
            body
        )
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
        uiStore.closeLightbox()
        uiStore.dismissDocument()
        if let sheet = window.attachedSheet { window.endSheet(sheet) }
    }

    /// Closes the sheets and viewers a case left open, and returns once the
    /// window is key again, with no sheet or layer panel over it: a key
    /// focus scope that ends with a layer's panel open would leave that panel
    /// key in the inactive app (`ForegroundTest.leaveKeyFocus`). The viewers'
    /// layers close first, while the sheet they show over is still open.
    func closeSheetsAndViewerWithKeyFocus() async throws {
        target.uiStore.closeLightbox()
        target.uiStore.dismissDocument()
        try await settled("the viewers to close (key \(keyWindowName))") {
            NSApp.keyWindow === (window.attachedSheet ?? window)
        }
        await closeSheetsAndViewer()
        try await settled("the sheets to close (key \(keyWindowName))") {
            window.attachedSheet == nil && NSApp.keyWindow === window
        }
    }

    /// The type of the app's key window and of its content, for a failure.
    private var keyWindowName: String {
        guard let key = NSApp.keyWindow else { return "none" }
        let content = key.contentView.map { " \(Swift.type(of: $0))" } ?? ""
        return "\(Swift.type(of: key))\(content)"
    }

    /// Returns once the app has settled after the test's last interaction
    /// and `condition` holds (`Wait.untilSettled`). Throws `Wait.Unsettled`
    /// naming `what` after `seconds`.
    func settled(
        _ what: @autoclosure () -> String = "the app to settle",
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        guard let fake else {
            try await Wait.untilSettled(
                what(),
                window: window,
                app: RunningApp.host,
                within: seconds,
                file: file,
                line: line,
                condition
            )
            return
        }
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        for other in beside {
            try await Wait.untilSettled(
                window: other,
                fake: fake.line,
                before: end,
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
            before: end,
            file: file,
            line: line,
            condition,
            waitForWindow: {
                try await self.waitForKeys(of: self.window, before: $0)
            }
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
    /// focus scope (`withKeyFocus`).
    static func show(_ window: NSWindow) async throws {
        window.animationBehavior = .none
        try AppHostedWindow.putOnDisplay(window)
        try await ForegroundTest.giveUpLaunchKeyFocus()
        guard KeyFocusCheck.turnHeld else {
            window.orderFront(nil)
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
    }
}
