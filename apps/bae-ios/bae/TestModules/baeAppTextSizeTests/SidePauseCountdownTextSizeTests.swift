import UIKit
import XCTest

@testable import baeAppTestSupport

/// The side pause over the open library while its countdown runs, at an
/// accessibility text size.
///
/// Spec, §7.3 Side or disc: every device counts down to the same moment.
@MainActor
final class SidePauseCountdownTextSizeTests: HostedTestCase {
    /// At an accessibility text size the line is wider than the alert, so it
    /// wraps, and its words stay whole.
    func testACountdownThatWrapsCountsDownAndLaysOutNothing() async throws {
        let pause = try await openSidePause(textSize: .accessibilityExtraExtraExtraLarge)
        let line = try await pause.screen.element(.text("The next side starts in 10 seconds."))
        let label = try XCTUnwrap(line.object as? UILabel)
        XCTAssertGreaterThanOrEqual(label.bounds.height, 2 * label.font.lineHeight)
        try await countDown(pause)
        XCTAssertLessThanOrEqual(
            label.sizeThatFits(CGSize(width: label.bounds.width, height: .infinity)).height,
            label.bounds.height.rounded(.up)
        )
    }
}
