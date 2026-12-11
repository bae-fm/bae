import BaeKit
import SwiftUI

@testable import ComponentShots
@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The album page's cover sheet (`mac.album.change-cover`), over the
    /// library window with the album open: the release's cover, two covers
    /// from Discogs and three image files of the release.
    static let albumCoverScenes: [ShotScene] = [
        ShotScene(
            id: "mac.album.change-cover",
            size: albumCoverSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumCoverStage(linked: true)
        },
        ShotScene(
            id: "mac.album.change-cover.no-linked-release",
            size: albumCoverSize,
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            albumCoverStage(linked: false)
        },
    ]

    private static let albumCoverSize = CGSize(width: 1_200, height: 1_020)

    /// `mac.album.change-cover.no-linked-release` draws the release with no
    /// catalog release linked: no catalog section and no Refresh. The sheet
    /// is the one the album page presents: `CoverSheetView` in its
    /// `CoverGalleryFrame`, raised over the window as a modal.
    @MainActor
    private static func albumCoverStage(linked: Bool) -> ShotStage {
        let size = albumCoverSize
        let uiStore = UiStore()
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 4,
            openAlbum: true
        )
        let gallery =
            linked
            ? boardReleaseGallery()
            : boardReleaseGallery(remotes: [], linked: false)
        let images = coverGalleryImages(of: "Low Tide Hours")
        let lightboxLoad = LightboxImageLoad()
        uiStore.presentSizedModal(
            size: CoverGalleryFrame.modalSize(in:)
        ) {
            CoverSheetView(
                owner: .release(
                    id: "rel-board-0",
                    open: {
                        .fixedGallery(gallery)
                    }
                ),
                lightboxLoad: lightboxLoad,
                onFindRelease: {},
                refreshCovers: {},
                onSelect: { _ in },
                onDone: {}
            )
            .environment(images)
        }
        return ShotStage(
            ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: size
            ),
            images: images
        ) {
            (backing.session.albums.list?.positionCount ?? 0) > 0
        }
    }

}
