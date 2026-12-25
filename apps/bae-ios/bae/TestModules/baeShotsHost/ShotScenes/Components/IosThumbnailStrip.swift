import BaeKit
import FakeCore
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosThumbnailStrip` on the image viewer's black: on the first picture
    /// and on a booklet spread.
    static let iosThumbnailStripScenes: [ShotScene] = [
        strip("ios.component.thumbnail-strip.first"),
        strip(
            "ios.component.thumbnail-strip.spread-shown",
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
                IosThumbnailStrip(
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
