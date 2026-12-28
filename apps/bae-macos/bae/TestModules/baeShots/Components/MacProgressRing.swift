import BaeKit
import BaeKitStore
import MacComponents
import SwiftUI

@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacProgressRing`, which draws a file moving to the cloud and a file
    /// pinned to this Mac alike, in the accent.
    public static var macProgressRingScenes: [ShotScene] {
        [
            component("mac.component.progress-ring.progress", height: 40) {
                MacProgressRing(
                    .followed(
                        OutboxStore(
                            uploadsPaused: false,
                            fileShares: .fileShares(holding: ["file": 0.4])
                        )
                        .fileShare(forFile: "file"),
                        turnsWithoutShare: false
                    )
                )
            },
            component("mac.component.progress-ring.turning", height: 40) {
                MacProgressRing(.turning)
            },
            component("mac.component.progress-ring.on-the-stage", height: 40) {
                MacProgressRing(.fixed(0.4), onStage: true)
                    .padding(8)
                    .background(Theme.backdrop)
            },
        ]
    }
}
