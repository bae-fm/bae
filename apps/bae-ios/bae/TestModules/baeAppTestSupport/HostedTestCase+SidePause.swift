import BaeKit
import FakeCore
import ShownClock
import UIKit
import XCTest

/// The side pause over the open library, and the clock it counts down by.
struct SidePause {
    static let until = Date(timeIntervalSinceReferenceDate: 0)

    let screen: HostedScreen
    let clock: ShownClock
}

extension HostedTestCase {
    /// Opens the library with playback paused at the end of side A, its
    /// countdown with 10 seconds left.
    @MainActor
    func openSidePause(textSize: UIContentSizeCategory? = nil) async throws -> SidePause {
        let clock = ShownClock(SidePause.until.addingTimeInterval(-9.9))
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
                                until: SidePause.until
                            )
                        )
                    )
                )
            )
        )
        try await player.screen.untilSettled("the side pause to show") {
            player.screen.find(.text("The next side starts in 10 seconds.")) != nil
        }
        return SidePause(screen: player.screen, clock: clock)
    }

    /// Passes a second of the countdown, and expects its line to count down
    /// within the budget, which lays out nothing.
    @MainActor
    func countDown(_ pause: SidePause) async throws {
        let over = try await pause.screen.performing(
            .countDown,
            settling: "the countdown to reach 9 seconds",
            until: {
                pause.screen.find(.text("The next side starts in 9 seconds.")) != nil
            }
        ) {
            pause.clock.now = SidePause.until.addingTimeInterval(-8.9)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
