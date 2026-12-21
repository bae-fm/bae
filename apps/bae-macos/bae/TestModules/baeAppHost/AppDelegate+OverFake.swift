import BaeKit
import BaeKitServices
import FakeCore
import SettingsWindow

@testable import bae
@testable import baeAppTestSupport

extension AppDelegate {
    /// The app's delegate over a test's fake host, before it shows anything.
    static func overFake(
        _ host: FakeBridgeHost,
        wiring: HostWiring,
        restoresPlaybackOnLaunch: Bool,
        scannerCamera: ScannerCamera? = nil,
        openLocalHandle: @escaping FakeWelcomeApp.OpenHandle
    ) -> AppDelegate {
        AppDelegate(
            runtime: .application,
            scannerCamera: scannerCamera ?? { _ in .unavailable },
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
                    openLocalHandle: openLocalHandle
                )
            }
        )
    }
}
