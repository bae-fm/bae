import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacPictureChoice`, one shot for each row of its preview: each option's
    /// picture is a slot, as the preview's are.
    static let macPictureChoiceScenes: [ShotScene] = [
        pictureChoice("mac.component.picture-choice.second-chosen", .more),
        pictureChoice("mac.component.picture-choice.first-chosen", .less),
    ]

    private static func pictureChoice(
        _ id: String,
        _ selected: BridgeAlbumHeadDetail
    ) -> ShotScene {
        component(id, height: 100) {
            MacPictureChoice(
                label: "Detail",
                values: [BridgeAlbumHeadDetail.less, .more],
                selected: selected,
                title: { $0.title },
                onSelect: { _ in },
                picture: { _ in
                    PreviewSlot("Picture")
                        .fixedSize(
                            horizontal: true,
                            vertical: false
                        )
                }
            )
            .padding(ThemeSpace.edge)
        }
    }
}
