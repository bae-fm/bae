import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosGalleryStrip` on the image viewer's black: on the first picture
    /// and on a booklet spread.
    static let iosGalleryStripScenes: [ShotScene] = [
        strip("ios.component.gallery-strip.first"),
        strip(
            "ios.component.gallery-strip.spread-shown",
            shown: "Your files:booklet.jpg"
        ),
    ]

    private static func strip(
        _ id: String,
        shown: String? = nil,
        stalling: Set<String> = []
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            let gallery = BoardGallery.gallery(cover: shown)
                .shown(focus: nil)
            let stalled = BoardGallery.stalled(
                BoardGallery.sample,
                sources: stalling,
                shown: shown
            )
            let images = BoardGallery.store(stalling: Set(stalled))
            return ShotStage(
                IosGalleryStrip(
                    groups: gallery.stripGroups,
                    shown: gallery.shown?.picture.key ?? .saved
                ) { _ in }
                .background(Theme.imageViewer)
                .environment(images),
                isReady: { images.unansweredImages == stalled.count }
            )
        }
    }
}
