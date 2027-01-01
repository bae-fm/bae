import AlbumGrid
import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import Testing

@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's primary window over a test's delegate, on the test's display
/// while `body` runs, with the counter of the work its views do.
@MainActor
enum PrimaryWindow {
    static func with<Result>(
        over delegate: AppDelegate,
        defaults: UserDefaults = .standard,
        _ body: (NSWindow, ViewWorkCounter) async throws -> Result
    ) async throws -> Result {
        let recorder = MotionRecorder()
        let controller = controller(
            over: delegate,
            recorder: recorder,
            panels: SystemPanel.Asked(),
            defaults: defaults
        )
        let window = try #require(controller.window)
        // The window keeps no reference to its controller.
        defer { withExtendedLifetime(controller) {} }
        return try await show(
            window,
            over: delegate,
            afterShutdown: {},
            { try await body(window, recorder.viewWork) }
        )
    }

    /// Makes a delegate's primary windows as `controller` does, on the test's
    /// display: for a test whose delegate opens its windows itself, and so
    /// opens another one after the person closed the last. `links` records the
    /// addresses that the windows open.
    static func maker(
        recorder: MotionRecorder,
        links: OpenedLinks = OpenedLinks()
    ) -> AppDelegate.MakeMainWindow {
        { delegate, onClose in
            weak var made: NSWindow?
            let controller = controller(
                over: delegate,
                recorder: recorder,
                panels: SystemPanel.Asked(),
                links: links,
                onClose: {
                    onClose()
                    // The app lets a closed window go. The test still holds
                    // it, so its views go here.
                    made?.contentViewController = nil
                }
            )
            made = controller.window
            // Cascading would move the window off the place it is given.
            controller.shouldCascadeWindows = false
            if let window = controller.window {
                window.animationBehavior = .none
                #expect(throws: Never.self) {
                    try LeasedDisplay.put(window, at: .topLeft)
                }
            }
            return controller
        }
    }

    /// The window that `delegate`, made with `maker`, opens as launch does,
    /// while `body` runs.
    static func opened<Result>(
        by delegate: AppDelegate,
        afterShutdown: () -> Void,
        _ body: (NSWindow) async throws -> Result
    ) async throws -> Result {
        delegate.showMainWindow()
        let window = try #require(delegate.mainWindow?.window)
        return try await show(
            window,
            over: delegate,
            afterShutdown: afterShutdown
        ) { try await body(window) }
    }

    /// Shows `window`, runs `body`, and then closes the library and each
    /// primary window that is open.
    private static func show<Result>(
        _ window: NSWindow,
        over delegate: AppDelegate,
        afterShutdown: () -> Void,
        _ body: () async throws -> Result
    ) async throws -> Result {
        defer {
            delegate.prepareForLibraryShutdown()
            afterShutdown()
            close(window)
            // The window the delegate opened after `window` closed.
            if let reopened = delegate.mainWindow?.window, reopened !== window {
                close(reopened)
            }
        }
        // The window opens in the inactive app, and a case takes the key
        // focus only for its steps that need it (`KeyFocusScope`).
        try await HarnessWindow.show(window)
        return try await body()
    }

    private static func close(_ window: NSWindow) {
        if let sheet = window.attachedSheet { window.endSheet(sheet) }
        window.close()
        window.contentViewController = nil
    }

    /// Builds the test's primary window with the clock and animations fixed,
    /// reading the app's preferences from `defaults`. `links` records the
    /// addresses that it opens.
    static func controller(
        over delegate: AppDelegate,
        recorder: MotionRecorder,
        panels: SystemPanel.Asked,
        defaults: UserDefaults = .standard,
        links: OpenedLinks = OpenedLinks(),
        onClose: @escaping () -> Void = {}
    ) -> MainWindowController {
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { [unowned delegate] in
                delegate.appService?.mainAppMenuTarget
            },
            motionRecorder: recorder,
            filePanels: panels,
            root: {
                $0.environment(\.clockNow, Date(timeIntervalSince1970: 0))
                    .transaction {
                        $0.animation = nil
                        $0.disablesAnimations = true
                    }
                    .environment(\.albumGridAnimates, false)
                    .defaultAppStorage(defaults)
                    .recordingOpenedLinks(in: links)
            },
            onClose: onClose
        )
        controller.window?.holdsSpinnersStill = true
        return controller
    }
}
