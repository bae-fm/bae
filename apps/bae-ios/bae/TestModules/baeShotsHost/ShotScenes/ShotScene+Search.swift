@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// Search open in the library screen (`ios.search.`), as the boards
    /// draw it, with the boards' track in the bar.
    static let searchScenes: [ShotScene] = [
        // Open with nothing typed: Albums stays under the field.
        ShotScene(id: "ios.search.open") {
            let shot = ShotLibrary()
            let albums = shot.awaited(
                BridgeListQueries.fixed(
                    BoardLibrary.albums,
                    answers: shot.answers,
                    extra: .albums(
                        .albumGrid(
                            canShuffle: true,
                            grouped: false,
                            everyCardShowsArtistLine: true
                        )
                    )
                )
            )
            shot.library = Library(albumList: { _, _ in .unmarked(albums) })
            return searchScreen(shot, text: "")
        },
        // Typed text whose results have not arrived.
        ShotScene(id: "ios.search.typing") {
            let shot = ShotLibrary()
            shot.library = Library(
                librarySearch: {
                    LibrarySearch(
                        setQuery: { _ in 1 },
                        values: PulledValues(read: {
                            try await Task.sleep(for: .seconds(3600))
                            throw CancellationError()
                        })
                    )
                }
            )
            return searchScreen(shot, text: "low ti")
        },
        ShotScene(id: "ios.search.results") {
            searchScreen(answering: BoardSearch.lowTideResults, text: "low tide")
        },
        ShotScene(
            id: "ios.search.track-menu",
            touches: [.hold("Harbor Lights, Mara Quill, Low Tide Hours, 4:32")]
        ) {
            searchScreen(answering: BoardSearch.lowTideResults, text: "low tide")
        },
        ShotScene(id: "ios.search.results.none") {
            searchScreen(answering: BoardSearch.noResults, text: "zzz")
        },
        ShotScene(id: "ios.search.results.failed") {
            let shot = ShotLibrary()
            let values: PulledValues<BridgeLibrarySearchSnapshot> = shot.awaited(
                PulledValues(read: {
                    throw BridgeError.Diagnostic(
                        category: .databaseBusy,
                        detail: "database is locked"
                    )
                })
            )
            shot.library = Library(
                librarySearch: { LibrarySearch(setQuery: { _ in 1 }, values: values) }
            )
            return searchScreen(shot, text: "low tide")
        },
    ]

    /// Search for `text`, which finds `results`.
    private static func searchScreen(
        answering results: BridgeSearchResults,
        text: String
    ) -> ShotStage {
        let shot = ShotLibrary()
        let values = shot.awaited(
            PulledValues.fixed(
                BridgeLibrarySearchSnapshot(query: text, results: results, requestRevision: 1)
            )
        )
        if results.found {
            // Found results read the person's playlists for the track menu.
            let canCreate = shot.awaited(PulledValues.fixed(true))
            shot.library = Library(
                librarySearch: { LibrarySearch(setQuery: { _ in 1 }, values: values) },
                playlistReads: PlaylistReads(canCreatePlaylist: { canCreate })
            )
        }
        else {
            shot.library = Library(
                librarySearch: { LibrarySearch(setQuery: { _ in 1 }, values: values) }
            )
        }
        return searchScreen(shot, text: text)
    }

    /// The library screen with Search open on `text`, in `shot`'s library.
    private static func searchScreen(_ shot: ShotLibrary, text: String) -> ShotStage {
        shot.playing()
        let browse = LibraryBrowse()
        browse.search.isOpen = true
        browse.search.text = text
        return shot.stage(IosLibraryScreenContainer(browse: browse))
    }
}
