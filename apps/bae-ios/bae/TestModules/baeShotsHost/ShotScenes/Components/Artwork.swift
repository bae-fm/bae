import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `Artwork`: a cover, the tile of a release with none, and a round
    /// picture. The preview's other rows draw for the design only.
    static var artworkScenes: [ShotScene] {
        [
            pictured("ios.component.artwork.cover") {
                Artwork(picture("Low Tide Hours"))
                    .frame(width: 120, height: 120)
                    .background(Theme.surfaceElevated)
            },
            pictured("ios.component.artwork.missing") {
                Artwork(nil)
                    .frame(width: 120, height: 120)
                    .background(Theme.surfaceElevated)
            },
            pictured("ios.component.artwork.round") {
                Artwork(picture("Low Tide Hours"), round: true)
                    .frame(width: 120, height: 120)
                    .background(Theme.surfaceElevated)
            },
        ]
    }
}
