import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import MacComponents
import Testing

@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's primary window before a library opens, with a test's fake host.
@MainActor
struct FakeWelcomeApp {
    typealias OpenHandle =
        @Sendable (String, Bool, BridgeLibraryOpening) throws -> AppHandle

    let window: NSWindow
    let counter: ViewWorkCounter
    private let delegate: AppDelegate

    var libraryIsOpen: Bool { delegate.hasShell }

    static func with<Result>(
        host: FakeBridgeHost,
        openLocalHandle: OpenHandle? = nil,
        _ body: (FakeWelcomeApp) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            defer { host.line.close() }
            let delegate = welcomeDelegate(
                over: host,
                openLocalHandle: openLocalHandle
            )
            let folder = FileManager.default.temporaryDirectory
                .appendingPathComponent(UUID().uuidString, isDirectory: true)
            let recorder = try MotionRecorder(folder: folder)
            defer {
                do {
                    try FileManager.default.removeItem(at: folder)
                }
                catch {
                    Issue.record(error, "the recorder's folder was not removed")
                }
            }
            let controller = MainWindowController(
                appDelegate: delegate,
                library: { [unowned delegate] in
                    delegate.appService?.mainAppMenuTarget
                },
                motionRecorder: recorder,
                filePanels: SystemPanel.Asked(),
                onClose: {}
            )
            guard let window = controller.window else {
                preconditionFailure(
                    "the primary window controller has its window"
                )
            }
            defer {
                delegate.prepareForLibraryShutdown()
                delegate.appService?.deactivateMediaControls()
                if let sheet = window.attachedSheet { window.endSheet(sheet) }
                window.close()
                window.contentViewController = nil
            }
            try await AppHostedWindow.putOnDisplay(window)
            window.animationBehavior = .none
            NSApp.activate(ignoringOtherApps: true)
            controller.showWindow(nil)
            return try await body(
                Self(
                    window: window,
                    counter: recorder.viewWork,
                    delegate: delegate
                )
            )
        }
    }

    private static func welcomeDelegate(
        over host: FakeBridgeHost,
        openLocalHandle: OpenHandle?
    ) -> AppDelegate {
        let delegate = AppDelegate(
            runtime: .application,
            heldAnswers: nil,
            bugReports: .recording()
        ) { bugReports in
            ApplicationServices(
                host: host,
                wiring: host.wiring(),
                diagnostics: BaeDiagnostics.disabled(bugReporter: bugReports),
                deviceName: "Test Mac",
                bugReports: bugReports,
                openLocalHandle: openLocalHandle
            )
        }
        delegate.presentWelcome(mode: nil)
        return delegate
    }
}
