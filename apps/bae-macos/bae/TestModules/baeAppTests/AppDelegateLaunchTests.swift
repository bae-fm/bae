import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

/// The order of what `AppDelegate` starts as it is built.
@MainActor
@Suite("AppDelegate launch")
struct AppDelegateLaunchTests {
    /// Building the services can stop the process, such as when the library
    /// host cannot start, and a crash reporter that has not started records
    /// no crash.
    @Test("crash reporting starts before the app builds its services")
    func crashReportingStartsBeforeServices() {
        let host = FakeBridgeHost()
        defer { host.line.close() }
        let wiring = host.wiring()
        var steps: [String] = []

        _ = AppDelegate.overFake(
            host,
            wiring: wiring,
            restoresPlaybackOnLaunch: false,
            scannerCamera: { _ in .unavailable },
            openLocalHandle: wiring.openHandle,
            startCrashReporting: { steps.append("crash reporting") },
            willBuildServices: { steps.append("services") }
        )

        #expect(steps == ["crash reporting", "services"])
    }
}
