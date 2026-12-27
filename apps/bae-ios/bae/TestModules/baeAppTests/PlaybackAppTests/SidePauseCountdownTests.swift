import XCTest

@testable import baeAppTestSupport

/// The side pause over the open library while its countdown runs.
///
/// Spec, §7.3 Side or disc: every device counts down to the same moment.
@MainActor
final class SidePauseCountdownTests: HostedTestCase {
    func testACountdownCountsDownAndLaysOutNothing() async throws {
        let pause = try await openSidePause()
        try await countDown(pause)
        let line = try await pause.screen.element(.text("The next side starts in 9 seconds."))
        XCTAssertTrue(line.traits.contains(.updatesFrequently))
    }
}
