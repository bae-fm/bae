import BaeKit
import SwiftUI

@testable import ComponentShots
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The library window with the first album open and Detail at More
    /// (`mac.library.albums.album-open-more-detail`): the album page's head
    /// shows the release's edition and copy lines under the artist and year.
    static var albumMoreDetailScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.library.albums.album-open-more-detail",
                size: albumMoreDetailSize,
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let uiStore = UiStore()
                let detailAnswered = AlbumDetailAnswered()
                let backing = boardLibraryBacking(
                    uiStore: uiStore,
                    albumCount: 4,
                    openAlbum: true,
                    detailAnswered: detailAnswered
                )
                let images = coverGalleryImages()
                return ShotStage(
                    ShotScenes.libraryWindow(
                        uiStore: uiStore,
                        backing: backing,
                        playbackStore: boardPlayback(),
                        images: images,
                        configStore: PreviewData.makeConfigStore(
                            libraryFullWidth: false,
                            albumHeadDetail: .more,
                            castEnabled: true
                        ),
                        size: albumMoreDetailSize
                    ),
                    images: images
                ) {
                    backing.session.albums.list?.delivered != nil
                        && detailAnswered.answered
                }
            }
        ]
    }

    private static let albumMoreDetailSize = CGSize(width: 1_200, height: 1_020)
}
