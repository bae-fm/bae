import BaeKit
import FakeCore
import ShownClock
import UIKit
import XCTest

@testable import baeAppTestSupport

/// The side pause over the open library while its countdown runs.
///
/// Spec, §7.3 Side or disc: every device counts down to the same moment.
@MainActor
final class SidePauseCountdownTests: HostedTestCase {
    private static let until = Date(timeIntervalSinceReferenceDate: 0)

    func testACountdownCountsDownAndLaysOutNothing() async throws {
        let pause = try await openPause()
        try await countDown(pause)
        let line = try await pause.screen.element(.text("The next side starts in 9 seconds."))
        XCTAssertTrue(line.traits.contains(.updatesFrequently))
    }

    /// At an accessibility text size the line is wider than the alert, so it
    /// wraps, and its words stay whole.
    func testACountdownThatWrapsCountsDownAndLaysOutNothing() async throws {
        try skipWhereNoTextScales()

        let pause = try await openPause(textSize: .accessibilityExtraExtraExtraLarge)
        let line = try await pause.screen.element(.text("The next side starts in 10 seconds."))
        let label = try XCTUnwrap(line.object as? UILabel)
        XCTAssertGreaterThanOrEqual(label.bounds.height, 2 * label.font.lineHeight)
        try await countDown(pause)
        XCTAssertLessThanOrEqual(
            label.sizeThatFits(CGSize(width: label.bounds.width, height: .infinity)).height,
            label.bounds.height.rounded(.up)
        )
    }

    private struct Pause {
        let screen: HostedScreen
        let clock: ShownClock
    }

    /// Opens the library with playback paused at the end of side A, its
    /// countdown with 10 seconds left.
    private func openPause(textSize: UIContentSizeCategory? = nil) async throws -> Pause {
        let clock = ShownClock(Self.until.addingTimeInterval(-9.9))
        let player = try await PlayerFixture.open(for: self, clock: clock)
        if let textSize {
            player.screen.window.traitOverrides.preferredContentSizeCategory = textSize
        }
        player.library.handle.deliverPlayback(
            .fake(
                .paused(
                    track: PlayerFixture.track,
                    reason: .sideEnded(
                        prompt: BridgeSidePausePrompt(
                            id: "side-pause",
                            ended: .sided(sideLetter: "A"),
                            countdown: BridgeCountdown(
                                key: "core.playback.pause.side_ended.countdown",
                                until: Self.until
                            )
                        )
                    )
                )
            )
        )
        try await player.screen.untilSettled("the side pause to show") {
            player.screen.find(.text("The next side starts in 10 seconds.")) != nil
        }
        return Pause(screen: player.screen, clock: clock)
    }

    private func countDown(_ pause: Pause) async throws {
        let over = try await pause.screen.performing(
            .countDown,
            settling: "the countdown to reach 9 seconds",
            until: {
                pause.screen.find(.text("The next side starts in 9 seconds.")) != nil
            }
        ) {
            pause.clock.now = Self.until.addingTimeInterval(-8.9)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
