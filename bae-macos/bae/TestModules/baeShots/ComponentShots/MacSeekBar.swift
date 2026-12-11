import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSeekBar`, with what is held in one stretch, in two, and off.
    public static let macSeekBarScenes: [ShotScene] = [
        seekBar(
            "mac.component.seek-bar.playing",
            held: [BridgeTrackSpan(start: 0, end: 0.6)]
        ),
        seekBar(
            "mac.component.seek-bar.holes",
            held: [
                BridgeTrackSpan(start: 0, end: 0.3),
                BridgeTrackSpan(start: 0.55, end: 0.7),
            ]
        ),
        seekBar("mac.component.seek-bar.off", held: nil),
    ]

    /// The bar 1:42 into 5:03 with `held` of the track here; with no `held`,
    /// nothing plays.
    private static func seekBar(_ id: String, held: [BridgeTrackSpan]?)
        -> ShotScene
    {
        component(id, width: 840, height: 60) {
            MacSeekBar(
                line: held.map { _ in
                    PreviewData.trackLine(
                        positionMs: 102_000,
                        durationMs: 303_000
                    )
                },
                buffered: held.map { PreviewData.trackBuffered($0) },
                showRemainingTime: false,
                showsIdleClock: true,
                onSeek: { _ in },
                onToggleRemainingTime: nil
            )
            .frame(width: 840, height: 20)
        }
    }
}
