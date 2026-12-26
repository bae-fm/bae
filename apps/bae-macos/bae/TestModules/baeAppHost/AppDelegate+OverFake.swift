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
        makeMainWindow: @escaping MakeMainWindow = AppDelegate.primaryWindow
    ) -> AppDelegate {
        let restorePreferences = ScratchDefaults()
        restorePreferences.restoresPlaybackOnLaunch = restoresPlaybackOnLaunch
        return AppDelegate(
            runtime: .application,
            scannerCamera: scannerCamera,
            bugReports: .recording(),
            restorePreferences: restorePreferences,
            pasteboard: pasteboard,
            makeApplicationServices: { bugReports in
                ApplicationServices(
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
