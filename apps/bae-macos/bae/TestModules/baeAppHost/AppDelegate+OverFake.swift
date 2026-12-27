import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import ScratchDefaults
import SettingsWindow

@testable import bae
@testable import baeAppTestSupport

extension AppDelegate {
    /// The app's delegate over a test's fake host, before it shows anything.
    static func overFake(
        _ host: FakeBridgeHost,
        wiring: HostWiring,
        restoresPlaybackOnLaunch: Bool,
        scannerCamera: @escaping ScannerCamera,
        openLocalHandle: @escaping FakeWelcomeApp.OpenHandle,
        pasteboard: NSPasteboard = .general,
        makeMainWindow: @escaping MakeMainWindow = AppDelegate.primaryWindow,
        startCrashReporting: () -> Void = {},
        willBuildServices: @escaping () -> Void = {}
    ) -> AppDelegate {
        let restorePreferences = ScratchDefaults()
        restorePreferences.restoresPlaybackOnLaunch = restoresPlaybackOnLaunch
        return AppDelegate(
            runtime: .application,
            scannerCamera: scannerCamera,
            coreReporter: RecordingBugReporter(),
            restorePreferences: restorePreferences,
            pasteboard: pasteboard,
            startCrashReporting: startCrashReporting,
            makeApplicationServices: { _, bugReports in
                willBuildServices()
                return ApplicationServices(
                    host: host,
                    wiring: wiring,
                    diagnostics: FakeBridgeDiagnostics(line: host.line),
                    deviceName: "Test Mac",
                    librarySetup: host.librarySetup(
                        deviceName: "Test Mac",
                        wiring: wiring,
                        bugReporter: bugReports
                    ),
                    openLocalHandle: openLocalHandle,
                    defaults: ScratchDefaults()
                )
            },
            makeMainWindow: makeMainWindow
        )
    }
}

/// Runs `body` with `delegate` as the application's delegate, where the main
/// menu's commands for the app go, and then puts the running app's delegate
/// back. The test host's own delegate builds no application services, so its
/// Settings command is disabled.
@MainActor
func asApplicationDelegate(
    _ delegate: AppDelegate,
    _ body: () async throws -> Void
) async throws {
    let running = NSApp.delegate
    NSApp.delegate = delegate
    defer { NSApp.delegate = running }
    try await body()
}
