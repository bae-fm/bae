import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosPictureTile`, which the kept pictures draw: a square picture, one
    /// with a Kept chip, and another picture. The preview's round, main,
    /// selected and button rows draw for the design only.
    static let pictureTileScenes: [ShotScene] = [
        pictured("ios.component.picture-tile.square") {
            tile()
        },
        pictured("ios.component.picture-tile.kept-chip") {
            tile(chip: Text("Kept"))
        },
        pictured("ios.component.picture-tile.another-picture") {
            tile(picture: "Glass Weather")
        },
    ]

    private static func tile(picture name: String = "Juno Vale", chip: Text? = nil) -> some View {
        IosPictureTile(size: 72, chip: chip) {
            Artwork(picture(name))
        }
    }
}
