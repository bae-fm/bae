import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// The pages the library screen opens (`ios.library.artist`,
    /// `.composer`, `.work`, `.libraries`), each as the
    /// board draws it: over the library, with the boards' track in the bar,
    /// and named by the screen its back button returns to.
    static let libraryPageScenes: [ShotScene] = [
        ShotScene(id: "ios.library.artist") {
            artistPage(BoardLibrary.maraQuill)
        },
        ShotScene(id: "ios.library.artist.other-names") {
            artistPage(BoardLibrary.slowOrchards)
        },
        ShotScene(id: "ios.library.artist.menu", taps: "More") {
            artistPage(BoardLibrary.maraQuill)
        },
        ShotScene(id: "ios.library.artist.edit", taps: ["More", "Edit artist…"]) {
            artistPage(BoardLibrary.maraQuill)
        },
        // The board's field holds what the person typed, so the shot opens
        // the sheet over the page with that text, as the page opens it.
        ShotScene(id: "ios.library.artist.merge") {
            let detail = BoardLibrary.maraQuill
            return artistPage(detail, focusing: true) { page in
                page.sheet(isPresented: .constant(true)) {
                    ArtistMergeSheet(artist: detail.artist, text: .constant("Mara")) { _ in }
                }
            }
        },
        // The alert the page shows once the person picks the other artist.
        ShotScene(id: "ios.library.artist.merge-confirm") {
            let detail = BoardLibrary.maraQuill
            return artistPage(detail) { page in
                page.overlay {
                    ArtistMergeAlert(
                        artist: detail.artist,
                        other: BoardLibrary.maraMergeCandidates[0],
                        isPresented: .constant(true)
                    ) { _ in }
                }
            }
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
        ShotScene(id: "ios.library.libraries") {
            let shot = ShotLibrary()
            shot.listing(BoardLibrary.libraries)
            return shot.stage(LibrariesScreenContainer(back: Text("Albums")))
        },
    ]

    /// `detail`'s page, opened from Albums, with what `over` draws over it;
    /// with `focusing`, drawn once a field it shows has the focus. A merge's
    /// field finds the board's artists.
    private static func artistPage<Over: View>(
        _ detail: BridgeArtistDetail,
        focusing: Bool = false,
        over: (ArtistPageContainer) -> Over
    ) -> ShotStage {
        let shot = ShotLibrary()
        let artist = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == detail.artist.artistId ? detail : nil
            }
        )
        let candidates = BridgeListQueries.fixed(
            BoardLibrary.maraMergeCandidates,
            answers: shot.answers
        )
        shot.library = Library(
            artistDetail: { artist },
            artistMergeSearch: { _, _ in candidates }
        )
        shot.playing()
        let page = over(
            ArtistPageContainer(artistId: detail.artist.artistId, back: Text("Albums"))
        )
        return shot.stage(page, isDrawn: { focusing ? $0.windowHoldsFocus : true })
    }

    /// `detail`'s page, opened from Albums.
    private static func artistPage(_ detail: BridgeArtistDetail) -> ShotStage {
        artistPage(detail) { $0 }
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
}
