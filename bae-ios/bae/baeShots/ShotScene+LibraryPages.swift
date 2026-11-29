import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// The pages the library screen opens (`ios.library.artist`,
    /// `.composer`, `.work`, `.libraries`, `ios.album.`), each as the
    /// board draws it: over the library, with the boards' track in the bar,
    /// and named by the screen its back button returns to.
    static let libraryPageScenes: [ShotScene] = [
        ShotScene(id: "ios.library.artist") {
            artistPage(BoardLibrary.maraQuill)
        },
        ShotScene(id: "ios.library.artist.other-names") {
            artistPage(BoardLibrary.slowOrchards)
        },
        ShotScene(id: "ios.library.composer") {
            let shot = ShotLibrary()
            let composer = shot.awaited(
                KeyedDetailQuery.fixed(answers: shot.answers) {
                    (id: String) in
                    id == BoardComposers.adaLindqvist.composer.artistId
                        ? BoardComposers.adaLindqvist : nil
                }
            )
            let rows = shot.awaited(
                BridgeListQueries.fixed(BoardComposers.adaLindqvistRows, answers: shot.answers)
            )
            shot.library = Library(
                composerDetail: { composer },
                composerPageList: { _ in rows }
            )
            return composerPage(shot)
        },
        ShotScene(id: "ios.library.composer.failed") {
            let shot = ShotLibrary()
            let composer: DetailQuery<BridgeComposerDetail> = shot.failing(
                BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "database is locked"
                )
            )
            shot.library = Library(composerDetail: { composer })
            return composerPage(shot)
        },
        ShotScene(id: "ios.library.work") {
            let shot = ShotLibrary()
            let work = shot.awaited(
                KeyedDetailQuery.fixed(answers: shot.answers) {
                    (id: String) in
                    id == BoardComposers.lowTideSuite.work.workId
                        ? BoardComposers.lowTideSuite : nil
                }
            )
            shot.library = Library(workDetail: { work })
            shot.playing()
            return shot.stage(
                WorkPageContainer(
                    workId: BoardComposers.lowTideSuite.work.workId,
                    back: Text("Back")
                )
            )
        },
        ShotScene(id: "ios.album.page") {
            albumPage(BoardAlbum.lowTideHours)
        },
        ShotScene(id: "ios.album.record-sides") {
            albumPage(BoardAlbum.lowTideHoursOnVinyl)
        },
        ShotScene(id: "ios.library.libraries") {
            let shot = ShotLibrary()
            shot.listing(BoardLibrary.libraries)
            return shot.stage(LibrariesScreenContainer(back: Text("Albums")))
        },
    ]

    /// `detail`'s page, opened from Albums.
    private static func artistPage(_ detail: BridgeArtistDetail) -> ShotStage {
        let shot = ShotLibrary()
        let artist = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == detail.artist.artistId ? detail : nil
            }
        )
        shot.library = Library(artistDetail: { artist })
        shot.playing()
        return shot.stage(
            ArtistPageContainer(artistId: detail.artist.artistId, back: Text("Albums"))
        )
    }

    /// Ada Lindqvist's page, opened from Composers, as `shot` reads it.
    private static func composerPage(_ shot: ShotLibrary) -> ShotStage {
        shot.playing()
        return shot.stage(
            ComposerPageContainer(
                composerId: BoardComposers.adaLindqvist.composer.artistId,
                back: Text("Composers")
            )
        )
    }

    /// `detail`'s page, opened from Albums, its fourth track playing.
    private static func albumPage(_ detail: BridgeAlbumDetail) -> ShotStage {
        let shot = ShotLibrary()
        let album = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (request: BridgeAlbumDetailRequest) in
                request.albumId == detail.album.id ? detail : nil
            }
        )
        shot.library = Library(albumDetail: { album })
        shot.playing()
        return shot.stage(AlbumPageContainer(albumId: detail.album.id, back: Text("Albums")))
    }
}
