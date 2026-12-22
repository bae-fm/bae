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
        openLocalHandle: @escaping FakeWelcomeApp.OpenHandle
    ) -> AppDelegate {
        AppDelegate(
            runtime: .application,
            scannerCamera: scannerCamera,
            bugReports: .recording(),
            restoresPlaybackOnLaunch: { restoresPlaybackOnLaunch },
            makeApplicationServices: { bugReports in
                ApplicationServices(
                    host: host,
                    wiring: wiring,
                    diagnostics: BaeDiagnostics.disabled(
                        bugReporter: bugReports
                    ),
                    deviceName: "Test Mac",
                    librarySetup: host.librarySetup(
                        deviceName: "Test Mac",
                        wiring: wiring,
                        bugReporter: bugReports
                    ),
                    openLocalHandle: openLocalHandle,
                    defaults: ScratchDefaults()
                )
            }
        )
    }
}
