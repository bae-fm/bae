import SwiftUI

@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosLightbox`, opened as the album's cover opens it: on a release
    /// file, a booklet spread, an embedded picture, while its picture loads,
    /// when it does not load, with Details for core's error behind that, with
    /// one picture and no strip, and on a saved cover from Discogs.
    static let iosLightboxScenes: [ShotScene] = {
        [
            lightbox("ios.component.lightbox.release-file-cover"),
            lightbox(
                "ios.component.lightbox.spread-shown",
                cover: "Your files:booklet.jpg"
            ),
            lightbox("ios.component.lightbox.embedded-cover", cover: "Embedded:Front"),
            lightbox("ios.component.lightbox.loading", fullSize: .stalls),
            lightbox(
                "ios.component.lightbox.loading-share-known",
                fullSize: .stalls,
                readShare: 0.4
            ),
            lightbox("ios.component.lightbox.failed", fullSize: .undecodable),
            lightbox("ios.component.lightbox.failed-details", fullSize: .failsToRead),
            lightbox("ios.component.lightbox.one-image", groups: "Your files:front.jpg"),
            lightbox(
                "ios.component.lightbox.discogs-cover",
                groups: "Cover:Cover;\(BoardGallery.sample)"
            ),
        ]
    }()

    private static func lightbox(
        _ id: String,
        groups: String = BoardGallery.sample,
        cover: String? = nil,
        fullSize: BoardGallery.FullSize = .loads,
        readShare: Double? = nil
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            galleryStage(
                groups,
                cover: cover,
                fullSize: fullSize,
                readShare: readShare
            )
        }
    }
}
