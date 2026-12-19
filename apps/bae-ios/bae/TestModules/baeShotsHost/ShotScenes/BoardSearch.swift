import BaeKit
import Foundation

/// What the search boards find.
enum BoardSearch {
    /// What the library finds for "low tide": the album, its artist, two
    /// tracks and a work.
    static let lowTideResults = BridgeSearchResults(
        albums: [
            BridgeAlbumSearchResult(
                id: BoardLibrary.id("Low Tide Hours"),
                title: "Low Tide Hours",
                year: 1992,
                artistLine: .named("Mara Quill"),
                cover: BoardArtwork.ref("Low Tide Hours")
            )
        ],
        artists: [
            BridgeArtistSummary(
                personId: BoardLibrary.id("Mara Quill"),
                name: "Mara Quill",
                countLine: BridgeCountLabel(key: "core.library.album_count", count: 24),
                image: BoardArtwork.ref("Mara Quill", type: .artist)
            )
        ],
        tracks: [
            searchTrack("Harbor Lights", "Mara Quill", "Low Tide Hours", 4, 32),
            searchTrack("Low Tide", "Odile Fen", "Copper Sky", 3, 58),
        ]
        .map { BridgeTrackRow(track: $0, current: nil) },
        composers: [],
        works: [
            BridgeWorkSummary(
                workId: BoardLibrary.id("Low Tide Suite"),
                title: "Low Tide Suite",
                composerNames: "Ada Lindqvist",
                representativeCover: BoardArtwork.ref("Blue Room Sessions")
            )
        ],
        found: true,
        sectionCounts: BridgeSearchSectionCounts(
            albums: 1,
            artists: 1,
            tracks: 2,
            composers: 0,
            works: 1
        )
    )

    /// What the library finds for text that matches nothing.
    static let noResults = BridgeSearchResults(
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
        _ artist: String,
        _ album: String,
        _ minutes: UInt32,
        _ seconds: UInt32
    ) -> BridgeListedTrack {
        BridgeListedTrack(
            trackId: BoardLibrary.id("\(album) \(title)"),
            display: BridgeTrackDisplay(
                title: title,
                artistLine: .named(artist),
                albumId: BoardLibrary.id(album),
                releaseId: BoardLibrary.id("\(album) release"),
                albumTitle: album,
                coverImage: BoardArtwork.ref(album)
            ),
            durationClock: BoardLibrary.clock(minutes, seconds),
            durationMs: (UInt64(minutes) * 60 + UInt64(seconds)) * 1_000,
            rating: .hidden
        )
    }
}
