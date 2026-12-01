import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// The gallery the album page's cover opens (`ios.album.gallery`): on the
    /// release's cover with the strip of every picture, while the picture
    /// loads, and after its tiles failed.
    static let galleryScenes: [ShotScene] = [
        ShotScene(id: "ios.album.gallery") {
            galleryStage()
        },
        ShotScene(id: "ios.album.gallery.loading") {
            galleryStage(fullSize: .stalls)
        },
        ShotScene(id: "ios.album.gallery.zoom-failed") {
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
        unlisted: Set<String> = [],
        stalling: Set<String> = [],
        fullSize: BoardGallery.FullSize = .loads
    ) -> ShotStage {
        let shot = ShotLibrary()
        let release = BoardAlbum.lowTideHours.shownRelease
        let gallery = BoardGallery.gallery(groups, cover: cover, unlisted: unlisted)
        let read = shot.awaited(
            KeyedDetailQuery<BridgeReleaseGallery, GalleryRequest<String>>
                .fixed(answers: shot.answers) { request in
                    request.subject == release.id ? gallery.shown(focus: request.focus) : nil
                }
        )
        shot.library = Library(releaseGallery: { _ in read })
        let stalled = BoardGallery.stalled(groups, sources: stalling, shown: cover)
        let images = BoardGallery.store(stalling: Set(stalled), fullSize: fullSize)
        let unanswered = stalled.count + (fullSize == .stalls ? 1 : 0)
        return shot.stage(
            GalleryContainer(releaseId: release.id, title: "Low Tide Hours")
                .environment(images),
            isReady: { images.unansweredImages == unanswered }
        )
    }
}
