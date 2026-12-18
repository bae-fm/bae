import AppKit
import BaeKit
import BaeKitViews
import Combine
import FakeCore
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

    var app: FakeApp {
        guard let fake else {
            preconditionFailure("The window needs a fake core.")
        }
        return fake
    }

    var handle: FakeAppHandle { app.handle }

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
    /// window gives the content it hosts, and runs `body`. A screen that
    /// presents sheets adds `.sheetStack()` or `.newPlaylistSheet()` itself.
    static func open<Screen: View, Result>(
        handle: @autoclosure () throws -> FakeAppHandle,
        size: CGSize = CGSize(width: 1_400, height: 900),
        debounceClock: any Clock<Duration> = ContinuousClock(),
        screen: @MainActor () -> Screen,
        _ body: (HarnessWindow) async throws -> Result
    ) async throws -> Result {
        try await GridHost.inForeground {
            try await FakeApp.with(handle: handle()) { app in
                let folder = FileManager.default.temporaryDirectory
                    .appendingPathComponent(
                        UUID().uuidString,
                        isDirectory: true
                    )
                // It counts the views' work, and records no pictures.
                let recorder = try MotionRecorder(folder: folder)
                defer {
                    do {
                        try FileManager.default.removeItem(at: folder)
                    }
                    catch {
                        Issue.record(
                            error,
                            "the recorder's folder was not removed"
                        )
                    }
                }
                let panels = SystemPanel.Asked()
                let content = app.primaryContent(
                    MainWindowChrome { screen() },
                    searchFocusRequests: PassthroughSubject(),
                    motionRecorder: recorder,
                    filePanels: panels,
                    debounceClock: debounceClock
                )
                return try await present(
                    content,
                    on: app,
                    size: size,
                    viewWork: recorder.viewWork,
                    panels: panels,
                    body
                )
            }
        }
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
        do {
            try await screen.show()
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

    /// Puts the window on the virtual display, as the key window of the
    /// active app.
    private func show() async throws {
        let window = window
        window.animationBehavior = .none
        try await AppHostedWindow.putOnDisplay(window)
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

    /// Closes the window, with the sheets and the picture viewer the test
    /// left open, and lets its views go before the next window opens.
    func close() async {
        await closeSheetsAndViewer()
        window.close()
        // The views leave with the content, so that no view of a closed
        // window lays out or reports again.
        window.contentViewController = nil
        windowClosed()
        await Self.letViewsGo()
    }

    /// What a use of the harness puts back once its window has closed, before
    /// the views go.
    func windowClosed() {}

    /// Closes the sheets and the picture viewer a test left open.
    func closeSheetsAndViewer() async {
        let uiStore = target.uiStore
        uiStore.dismissAllSheets()
        uiStore.newPlaylistSheet = nil
        uiStore.closeLightbox()
        if let sheet = window.attachedSheet { window.endSheet(sheet) }
    }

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
                core: AppHost.delegate.appService,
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

    /// Returns once the sheet of `shown`, when it has one, takes the keys.
    func waitForKeys(
        of shown: NSWindow,
        before deadline: ContinuousClock.Instant
    ) async throws {
        guard let sheet = shown.attachedSheet, !sheet.isKeyWindow else {
            return
        }
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: sheet),
                Wait.Notice(NSWindow.didEndSheetNotification, of: shown),
            ],
            by: deadline
        ) {
            sheet.isKeyWindow || shown.attachedSheet !== sheet
        }
    }
}
