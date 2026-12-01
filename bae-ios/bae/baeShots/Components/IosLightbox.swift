import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosLightbox`, opened as the album's cover opens it: on a release
    /// file, a booklet spread, a catalog's cover while the catalogs'
    /// pictures download, an embedded picture or a catalog's cover with no
    /// stored lists, while its picture loads, when it does not load, with
    /// Details for core's error behind that, and with one picture and no
    /// strip.
    static let iosLightboxScenes: [ShotScene] = {
        let sample = BoardGallery.sample
        let unstored =
            "Release files:front.jpg,back.jpg,booklet.jpg,disc.jpg;Embedded:Front,Back;Discogs:;Cover Art Archive:"
        let catalogs: Set = ["Discogs", "Cover Art Archive"]
        return [
            lightbox("ios.component.lightbox.release-file-cover"),
            lightbox(
                "ios.component.lightbox.spread-shown",
                cover: "Release files:booklet.jpg"
            ),
            lightbox(
                "ios.component.lightbox.catalog-cover-catalogs-loading",
                cover: "Cover Art Archive:Front",
                stalling: catalogs
            ),
            lightbox(
                "ios.component.lightbox.embedded-cover-no-stored-list",
                groups: unstored,
                cover: "Embedded:Front",
                unlisted: catalogs
            ),
            lightbox(
                "ios.component.lightbox.catalog-cover-no-stored-list",
                groups: unstored + "Front",
                cover: "Cover Art Archive:Front",
                unlisted: catalogs
            ),
            lightbox("ios.component.lightbox.loading", fullSize: .stalls),
            lightbox("ios.component.lightbox.failed", fullSize: .undecodable),
            lightbox("ios.component.lightbox.failed-details", fullSize: .failsToRead),
            lightbox("ios.component.lightbox.one-image", groups: "Release files:front.jpg"),
        ]
    }()

    private static func lightbox(
        _ id: String,
        groups: String = BoardGallery.sample,
        cover: String? = nil,
        unlisted: Set<String> = [],
        stalling: Set<String> = [],
        fullSize: BoardGallery.FullSize = .loads
    ) -> ShotScene {
        ShotScene(id: id, frame: .component) {
            galleryStage(
                groups,
                cover: cover,
                unlisted: unlisted,
                stalling: stalling,
                fullSize: fullSize
            )
        }
    }
}
