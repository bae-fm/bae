import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import Combine
import SwiftUI

@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae

extension ShotScene {
    /// The main window with a search typed into the title bar's field, the
    /// results card hanging under the field or saying there are no matches,
    /// as the boards draw them.
    static let searchScenes: [ShotScene] = [
        ShotScene(
            id: "mac.search.results",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            searchWindow(query: "low tide", results: lowTideResults)
        },
        ShotScene(
            id: "mac.search.results.none",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            searchWindow(query: "zzz", results: noResults)
        },
        ShotScene(
            id: "mac.search.track-menu",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            searchWindow(
                query: "low tide",
                results: lowTideResults,
                menuAt: CGPoint(x: 800, y: 318)
            )
        },
    ]

    /// What a search for "low tide" finds: an album, an artist and two
    /// tracks.
    private static let lowTideResults = BridgeSearchResults(
        albums: [
            BridgeAlbumSearchResult(
                id: "board-0",
                title: "Low Tide Hours",
                year: 1992,
                artistLine: .named("Mara Quill"),
                cover: cover("Low Tide Hours")
            )
        ],
        artists: [
            BridgeArtistSummary(
                personId: "artist-mara-quill",
                name: "Mara Quill",
                countLine: BridgeCountLabel(
                    key: "core.library.album_count",
                    count: 4
                ),
                image: BridgeImageRef(
                    id: "Mara Quill",
                    version: "1",
                    imageType: .artist
                )
            )
        ],
        tracks: [
            searchTrack(
                "Harbor Lights",
                artist: "Mara Quill",
                album: "Low Tide Hours",
                seconds: 272,
                stars: .five
            ),
            searchTrack(
                "Low Tide",
                artist: "Odile Fen",
                album: "Copper Sky",
                seconds: 238
            ),
        ]
        .map { BridgeTrackRow(track: $0, current: nil) },
        composers: [],
        works: [],
        found: true,
        sectionCounts: BridgeSearchSectionCounts(
            albums: 1,
            artists: 1,
            tracks: 2,
            composers: 0,
            works: 0
        )
    )

    /// What a search for "zzz" finds: nothing.
    private static let noResults = BridgeSearchResults(
        albums: [],
        artists: [],
        tracks: [],
        composers: [],
        works: [],
        found: false,
        sectionCounts: BridgeSearchSectionCounts(
            albums: 0,
            artists: 0,
            tracks: 0,
            composers: 0,
            works: 0
        )
    )

    private static func searchTrack(
        _ title: String,
        artist: String,
        album: String,
        seconds: UInt32,
        stars: BridgeStars? = nil
    ) -> BridgeListedTrack {
        BridgeListedTrack(
            trackId:
                "track-\(title.lowercased().replacingOccurrences(of: " ", with: "-"))",
            display: BridgeTrackDisplay(
                title: title,
                artistLine: .named(artist),
                albumId: "album-\(album)",
                releaseId: "release-\(album)",
                albumTitle: album,
                coverImage: cover(album)
            ),
            durationClock: BridgeDurationClock(
                negative: false,
                hours: nil,
                minutes: seconds / 60,
                seconds: seconds % 60
            ),
            durationMs: UInt64(seconds) * 1_000,
            rating: .stars(mine: stars)
        )
    }

    /// The library window with `query` typed in the search field, which has
    /// the keyboard focus, `results` in the card under it, and a track's menu
    /// open at `menuAt` when it is given.
    private static func searchWindow(
        query: String,
        results: BridgeSearchResults,
        menuAt: CGPoint? = nil
    ) -> ShotStage {
        let uiStore = UiStore()
        // The boards show the default album sort behind the search card.
        let suite = "fm.bae.shots.search.\(UUID().uuidString)"
        guard let defaults = UserDefaults(suiteName: suite) else {
            preconditionFailure("Cannot create search shot preferences")
        }
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            librarySearch: {
                LibrarySearch(
                    setQuery: { _ in },
                    values: .fixed(
                        BridgeLibrarySearchSnapshot(
                            query: query,
                            results: results,
                            requestRevision: 1
                        )
                    )
                )
            },
            defaults: defaults
        )
        let images = coverStore()
        let focus = SearchFocus()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            size: CGSize(width: 1200, height: 760),
            window: AnyView(MacMainWindowContainer())
        )
        let focused = window.environment(\.searchFocusRequests, focus.requests)
        return ShotStage(
            menuAt.map { AnyView(withTrackMenu(focused, at: $0)) }
                ?? AnyView(focused),
            images: images,
            isReady: { (backing.session.albums.list?.positionCount ?? 0) > 0 },
            // The title bar focuses the field when it hears a request, which
            // it can hear only once it is in the window, so the request goes
            // out at each read of the tree, until the field has the keyboard
            // and takes the query, and the card shows what it found.
            isDrawn: { host in
                focus.requests.send()
                return focus.types(query, in: host) && uiStore.showSearchPopover
            }
        )
    }
}
