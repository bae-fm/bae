import BaeKit
import SwiftUI

@testable import ImportConfirmation
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macCoverTileScenes: [ShotScene] = [
        coverTileScene("mac.component.cover-tile.resting", name: "front.jpg"),
        coverTileScene(
            "mac.component.cover-tile.selected",
            name: "front.jpg",
            selected: true
        ),
        coverTileScene(
            "mac.component.cover-tile.booklet-spread",
            name: "front.jpg",
            spread: true
        ),
        coverTileScene(
            "mac.component.cover-tile.cover-chip",
            name: "front.jpg",
            isCover: true
        ),
        coverTileScene(
            "mac.component.cover-tile.second-line",
            name: "front.jpg",
            countLine: "8 files"
        ),
        coverTileScene(
            "mac.component.cover-tile.long-name",
            name: "cover-front-scan-600dpi.jpg"
        ),
        coverTileScene(
            "mac.component.cover-tile.long-name-with-chip",
            name: "cover-front-scan-600dpi.jpg",
            isCover: true
        ),
    ]

    private static func coverTileScene(
        _ id: String,
        name: String,
        selected: Bool = false,
        isCover: Bool = false,
        spread: Bool = false,
        countLine: String? = nil
    ) -> ShotScene {
        component(
            id,
            width: spread ? 2 * 130 : 130,
            height: 176,
            images: coverImages()
        ) {
            MacCoverTile(
                picture: coverPicture(
                    name,
                    isCover: isCover,
                    spread: spread,
                    countLine: countLine
                ),
                selected: selected,
                onFocus: {},
                onOpenLightbox: {}
            )
        }
    }
}
