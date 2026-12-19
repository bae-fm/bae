import AppKit
import BaeKit
import BaeKitViews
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
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { [unowned delegate] in
                delegate.appService?.mainAppMenuTarget
            },
            motionRecorder: temporary.recorder,
            filePanels: SystemPanel.Asked(),
            root: {
                $0.environment(\.clockNow, Date(timeIntervalSince1970: 0))
                    .transaction {
                        $0.animation = nil
                        $0.disablesAnimations = true
                    }
            },
            onClose: {}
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
        window.holdsSpinnersStill = true
        // The window opens in the inactive app, and a case takes the key
        // focus only for its steps that need it (`KeyFocusScope`).
        try await HarnessWindow.show(window)
        return try await body(window, temporary.recorder.viewWork)
    }
}
