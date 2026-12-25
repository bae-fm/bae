import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `PictureTile`, which the kept pictures draw: a square picture, one
    /// with a Kept chip, and another picture. The preview's round, main,
    /// selected and button rows draw for the design only.
    static var pictureTileScenes: [ShotScene] {
        [
            pictured("ios.component.picture-tile.square") {
                tile()
            },
            pictured("ios.component.picture-tile.kept-chip") {
                tile(chip: Text("Kept"))
            },
            pictured("ios.component.picture-tile.another-picture") {
                tile(variant: 9)
            },
        ]
    }

    private static func tile(variant: Int = 1, chip: Text? = nil) -> some View {
        PictureTile(size: 72, chip: chip) {
            Artwork(.libraryImage(BoardArtwork.pictureVariant(of: "Juno Vale", variant: variant)))
        }
    }
}
