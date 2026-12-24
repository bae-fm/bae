import HostForeground
import XCTest

@testable import ShotsHarness
@testable import baeAppTestSupport

/// The shots bundle's principal class. It registers the bundle with the runner
/// of the Mac's foreground turns before XCTest starts a test, as the runner
/// requires of a bundle that opens windows, turns off the slide of AppKit's
/// sheets, and tells the runner when the bundle ends. XCTest makes it before
/// any test, so the tests take the turns from `foreground`.
@objc(ShotsHostRegistered)
final class ShotsHostRegistered: NSObject, XCTestObservation {
    @MainActor
    private static var registered: RunnerTurns?

    /// The runner's turns, from before the first test to the bundle's end.
    @MainActor
    static var foreground: RunnerTurns {
        guard let registered else {
            preconditionFailure(
                "the shots bundle's principal class registers before a test runs"
            )
        }
        return registered
    }

    private let session: HostForeground

    override init() {
        SheetSlide.turnOff()
        session = MainActor.assumeIsolated {
            let session = HostForeground(
                address: ProcessInfo.processInfo.environment["BAE_FOREGROUND"]
            )
            Self.registered = RunnerTurns(session: session)
            return session
        }
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    func testBundleDidFinish(_ testBundle: Bundle) {
        MainActor.assumeIsolated { [session] in
            session.finish()
            Self.registered = nil
        }
    }
}

/// The runner's turns in the Mac's foreground, during which the shots harness
/// captures each scene that needs the Mac's key focus.
@MainActor
struct RunnerTurns: ShotForeground {
    let session: HostForeground

    var testHostBundleIdentifiers: Set<String> { ReturnApp.testHosts }

    func inTurn<Result>(
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        try await ForegroundTest.run(using: session, body)
    }
}
