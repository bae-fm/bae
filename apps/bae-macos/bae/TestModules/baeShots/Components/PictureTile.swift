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
            variant: 6,
            chip: "Kept"
        ),
        pictureTile(
            "mac.component.picture-tile.selected",
            variant: 2,
            selected: true
        ),
        pictureTile("mac.component.picture-tile.button", button: "Discogs"),
        pictureTile(
            "mac.component.picture-tile.another-picture",
            variant: 9
        ),
    ]

    /// One tile at its default size, with its selection ring behind it when
    /// `selected`, and in a button that VoiceOver reads as `button` when it
    /// is given. `variant` names another picture of the person, as the board's
    /// variants draw it.
    private static func pictureTile(
        _ id: String,
        variant: Int? = nil,
        isMain: Bool = false,
        round: Bool = false,
        chip: LocalizedStringKey? = nil,
        selected: Bool = false,
        button: String? = nil
    ) -> ShotScene {
        component(id, height: 90, images: coverStore()) {
            let tile = PictureTile(
                image: variant.map {
                    BoardArtwork.variantPicture(of: "Juno Vale", variant: $0)
                } ?? cover("Juno Vale"),
                isMain: isMain,
                round: round,
                chip: chip
            )
            Group {
                if let button {
                    Button(action: {}, label: { tile })
                        .buttonStyle(.plain)
                        .accessibilityLabel(Text(verbatim: button))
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
