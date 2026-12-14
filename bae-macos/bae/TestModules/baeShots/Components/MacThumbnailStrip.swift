import AppKit
import BaeKit
import SwiftUI

@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacThumbnailStrip` of the lightbox's four images, on the first, and of
    /// two sources, one of which waits for its list.
    public static let macThumbnailStripScenes: [ShotScene] = [
        thumbnailStrip(
            "mac.component.thumbnail-strip.first",
            groups: lightboxGroups()
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.no-stored-list",
            groups: lightboxGroups()
                + [
                    LightboxGroup(
                        title: "Discogs",
                        items: [],
                        waiting: true
                    )
                ]
        ),
    ]

    private static func thumbnailStrip(
        _ id: String,
        groups: [LightboxGroup<GalleryPicture>]
    ) -> ShotScene {
        component(id, width: 560, height: 90, images: coverStore()) {
            MacThumbnailStrip(
                groups: groups,
                current: groups[0].items[0].id,
                onSelect: { _ in },
                onClickBeside: {}
            ) { item in
                Artwork(
                    content: item.image,
                    contentMode: .fit,
                    pointSize: 2 * MacThumbnailStripLayout.thumbnailHeight,
                    cornerRadius: nil,
                    turn: item.id == groups[0].items[0].id
                        ? .focused : .visible
                )
            }
            // The board's strip sits at the top of its cell.
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            .background(Theme.backdrop)
        }
    }
}
