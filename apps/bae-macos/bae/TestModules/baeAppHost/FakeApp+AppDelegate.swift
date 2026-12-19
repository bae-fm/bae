import BaeKit
import BaeKitServices
import FakeCore

@testable import bae
@testable import baeAppTestSupport

extension FakeApp {
    /// The app's delegate with this fake core's library open, as it is once
    /// the app has opened a library: the windows built over it show the
    /// library and run the app's own actions.
    func appDelegate() -> AppDelegate {
        let host = host
        let wiring = host.wiring()
        let delegate = AppDelegate.overFake(
            host,
            wiring: wiring,
            restoresPlaybackOnLaunch: false,
            openLocalHandle: wiring.openHandle
        )
        delegate.appService = service
        delegate.screen = .home
        return delegate
    }
}

extension AppDelegate {
    /// The app's delegate over a test's fake host, before it shows anything.
    static func overFake(
        _ host: FakeBridgeHost,
        wiring: HostWiring,
        restoresPlaybackOnLaunch: Bool,
        openLocalHandle: @escaping FakeWelcomeApp.OpenHandle
    ) -> AppDelegate {
        AppDelegate(
            runtime: .application,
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
                    bugReports: bugReports,
                    openLocalHandle: openLocalHandle
                )
            }
        )
    }
}
