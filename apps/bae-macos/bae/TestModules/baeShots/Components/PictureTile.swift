import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `PictureTile`, one shot for each row of its preview.
    public static let pictureTileScenes: [ShotScene] = [
        pictureTile("mac.component.picture-tile.square"),
        pictureTile("mac.component.picture-tile.round", round: true),
        pictureTile(
            "mac.component.picture-tile.main",
            isMain: true,
            round: true
        ),
        pictureTile(
            "mac.component.picture-tile.kept-chip",
            picture: .keptPicture(of: "Juno Vale", index: 2),
            chip: "Kept"
        ),
        pictureTile(
            "mac.component.picture-tile.selected",
            picture: .keptPicture(of: "Juno Vale", index: 2),
            selected: true
        ),
        pictureTile("mac.component.picture-tile.button", button: true),
        pictureTile(
            "mac.component.picture-tile.another-picture",
            picture: .keptPicture(of: "Juno Vale", index: 2)
        ),
    ]

    /// Which picture of a person a tile draws.
    private enum TilePicture {
        case own
        case keptPicture(of: String, index: Int)

        @MainActor
        var image: BridgeImageRef {
            switch self {
            case .own: ShotScene.cover("Juno Vale")
            case .keptPicture(let person, let index):
                BoardArtwork.keptPicture(of: person, index: index)
            }
        }
    }

    /// One tile at its default size, with its selection ring behind it when
    /// `selected`, and in a button when `button`.
    private static func pictureTile(
        _ id: String,
        picture: TilePicture = .own,
        isMain: Bool = false,
        round: Bool = false,
        chip: LocalizedStringKey? = nil,
        selected: Bool = false,
        button: Bool = false
    ) -> ShotScene {
        component(id, height: 90, images: coverStore()) {
            let tile = PictureTile(
                image: picture.image,
                isMain: isMain,
                round: round,
                chip: chip
            )
            Group {
                if button {
                    Button(action: {}, label: { tile })
                        .buttonStyle(.plain)
                }
                else {
                    tile.background {
                        PictureTile.selectionRing(
                            selected,
                            round: round,
                            size: PictureTile.defaultSize
                        )
                    }
                }
            }
        }
    }
}
