import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `Artwork`: a cover, the tile of a release with none, and a round
    /// picture.
    public static var artworkScenes: [ShotScene] {
        [
            component(
                "mac.component.artwork.cover",
                height: 136,
                images: coverStore()
            ) {
                Artwork(imageRef: cover("Low Tide Hours"), pointSize: 120)
            },
            component(
                "mac.component.artwork.missing",
                height: 136,
                images: coverStore()
            ) {
                Artwork(imageRef: nil, pointSize: 120)
            },
            component(
                "mac.component.artwork.round",
                height: 136,
                images: coverStore()
            ) {
                Artwork(
                    imageRef: cover("Low Tide Hours"),
                    pointSize: 120,
                    cornerRadius: nil
                )
                .frame(width: 120, height: 120)
                .clipShape(Circle())
            },
            component(
                "mac.component.artwork.ring",
                height: 136,
                images: coverStore()
            ) {
                Artwork(
                    imageRef: cover("Low Tide Hours"),
                    pointSize: 120,
                    ring: true
                )
            },
            component(
                "mac.component.artwork.shadow-tile",
                height: 136,
                images: coverStore()
            ) {
                Artwork(
                    imageRef: cover("Low Tide Hours"),
                    pointSize: 120,
                    shadow: .tile
                )
            },
            component(
                "mac.component.artwork.shadow-bar",
                height: 136,
                images: coverStore()
            ) {
                Artwork(
                    imageRef: cover("Low Tide Hours"),
                    pointSize: 120,
                    shadow: .bar
                )
            },
        ]
    }
}
