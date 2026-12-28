import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI

@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The gallery the album page's cover opens (`ios.album.lightbox`): on the
    /// release's cover with the strip of every picture, while the picture
    /// loads, and after its tiles failed.
    static let galleryScenes: [ShotScene] = [
        ShotScene(id: "ios.album.lightbox") {
            galleryStage()
        },
        ShotScene(id: "ios.album.lightbox.loading") {
            galleryStage(fullSize: .stalls)
        },
        ShotScene(id: "ios.album.lightbox.zoom-failed") {
            galleryStage(fullSize: .failsToRead)
        },
    ]

    /// The gallery of a release with `groups`, open on `cover`, drawn as the
    /// album page's cover opens it. The thumbnails of the `stalling` sources
    /// stay pulsing tiles, except the cover's, and a `fullSize` that stalls
    /// leaves the cover's own picture loading. The scene is ready once the
    /// read has answered and every other picture has.
    static func galleryStage(
        _ groups: String = BoardGallery.sample,
        cover: String? = nil,
        stalling: Set<String> = [],
        fullSize: BoardGallery.FullSize = .loads,
        readShare: Double? = nil
    ) -> ShotStage {
        let shot = ShotLibrary()
        let release = BoardAlbum.lowTideHours.shownRelease
        let gallery = BoardGallery.gallery(groups, cover: cover)
        let read = shot.awaited(
            KeyedDetailQuery<BridgeReleaseGallery, GalleryRequest<String>>
                .fixed(answers: shot.answers) { request in
                    request.subject == release.id ? gallery.shown(focus: request.focus) : nil
                }
        )
        shot.library = Library(releaseGallery: { read })
        let stalled = BoardGallery.stalled(groups, sources: stalling, shown: cover)
        let images = BoardGallery.store(
            stalling: Set(stalled),
            fullSize: fullSize,
            readShare: readShare
        )
        let unanswered = stalled.count + (fullSize == .stalls ? 1 : 0)
        return shot.stage(
            IosAlbumLightbox(releaseId: release.id)
                .environment(images),
            isReady: { images.unansweredImages == unanswered }
        )
    }
}
