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
        afterShutdown: () -> Void = {},
        _ body: (NSWindow, ViewWorkCounter) async throws -> Result
    ) async throws -> Result {
        let temporary = try TemporaryRecorder()
        defer { temporary.removeFolder() }
        let controller = controller(
            over: delegate,
            recorder: temporary.recorder,
            panels: SystemPanel.Asked()
        )
        let window = try #require(controller.window)
        defer {
            // The window keeps no reference to its controller.
            withExtendedLifetime(controller) {}
            delegate.prepareForLibraryShutdown()
            afterShutdown()
            if let sheet = window.attachedSheet { window.endSheet(sheet) }
            window.close()
            window.contentViewController = nil
        }
        // The window opens in the inactive app, and a case takes the key
        // focus only for its steps that need it (`KeyFocusScope`).
        try await HarnessWindow.show(window)
        return try await body(window, temporary.recorder.viewWork)
    }

    /// Builds the test's primary window with the clock and animations fixed.
    static func controller(
        over delegate: AppDelegate,
        recorder: MotionRecorder,
        panels: SystemPanel.Asked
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
            },
            onClose: {}
        )
        controller.window?.holdsSpinnersStill = true
        return controller
    }
}
