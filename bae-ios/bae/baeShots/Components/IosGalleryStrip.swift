import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosGalleryStrip` on the image viewer's black: on the first picture,
    /// on a booklet spread, on a catalog's cover, with the catalogs'
    /// pictures still downloading, and with the catalogs' lists not stored.
    static let iosGalleryStripScenes: [ShotScene] = [
        strip("ios.component.gallery-strip.first"),
        strip(
            "ios.component.gallery-strip.spread-shown",
            shown: "Release files:booklet.jpg"
        ),
        strip(
            "ios.component.gallery-strip.cover-from-a-catalog",
            shown: "Cover Art Archive:Front"
        ),
        strip(
            "ios.component.gallery-strip.pictures-loading",
            shown: "Cover Art Archive:Front",
            stalling: ["Discogs", "Cover Art Archive"]
        ),
        strip(
            "ios.component.gallery-strip.no-stored-list",
            unlisted: ["Discogs", "Cover Art Archive"]
        ),
    ]

    private static func strip(
        _ id: String,
        shown: String? = nil,
        unlisted: Set<String> = [],
        stalling: Set<String> = []
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let pictures = ReleaseGalleryPictures(
                BoardGallery.gallery(cover: shown, unlisted: unlisted)
            )
            let stalled = BoardGallery.stalled(
                BoardGallery.sample,
                sources: stalling,
                shown: shown
            )
            let images = BoardGallery.store(stalling: Set(stalled))
            return ShotStage(
                IosGalleryStrip(
                    groups: pictures?.groups ?? [],
                    shown: pictures?.cover?.id ?? ""
                ) { _ in }
                .background(Theme.imageViewer)
                .environment(images),
                isReady: { images.unansweredImages == stalled.count }
            )
        }
    }
}
