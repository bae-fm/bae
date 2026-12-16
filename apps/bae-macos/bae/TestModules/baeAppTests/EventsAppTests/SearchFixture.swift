import BaeKit
import FakeCore

@testable import baeTestSupport

/// The library behind the search tests, with a result for each query they type.
@MainActor
enum SearchFixture {
    static let farAlbum = "Album 00"
    static let farTrack = "Album 00 Track 50"
    static let topAlbum = "Album 39"
    static let importResult = "Album 38"
    static let guest = BridgeArtistSummary(
        personId: "person-guest-one",
        name: "Guest One",
        countLine: .init(key: "core.library.album_count", count: 1),
        image: nil
    )

    // The grid and the results show placeholders for this library's covers.
    static let albums = FakeAlbumPage.runLibrary()
        .map { page in
            var album = page.album
            var release = page.release
            album.cover = nil
            release.cover = nil
            return FakeAlbumPage(
                album: album,
                release: release,
                trackGroups: page.page.trackList.trackGroups
            )
        }

    static let people: FakePeopleState = {
        var state = FakePeopleState.runLibrary(albums: albums)
        state.works = state.persons.flatMap(\.works)
            .map {
                FakeWorkPage(work: $0.work)
            }
        state.artists.append(guest)
        state.persons.append(
            FakePerson(
                head: .init(
                    personId: guest.personId,
                    name: guest.name,
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: []
                ),
                sections: [
                    .init(kind: .albums, count: 1, shown: 1, showsSeeAll: false)
                ],
                albums: [.albums: [album(topAlbum).appearance]]
            )
        )
        return state
    }()

    static let farTrackRow: BridgeListedTrack = {
        let page = album(farAlbum)
        guard
            let track = page.page.trackList.trackGroups.flatMap(\.tracks)
                .first(where: { $0.title == farTrack })
        else {
            preconditionFailure(
                "The search test album has no track named \(farTrack)."
            )
        }
        return BridgeListedTrack(
            trackId: track.id,
            display: BridgeTrackDisplay(
                title: track.title,
                artistLine: page.album.artistLine,
                albumId: page.album.id,
                releaseId: page.release.id,
                albumTitle: page.album.title,
                coverImage: page.release.cover
            ),
            durationClock: track.durationClock,
            durationMs: 180_000,
            rating: track.rating
        )
    }()

    static let responses: [String: BridgeSearchResults] = [
        "Album 0": results(
            albums: [albumResult(farAlbum)],
            tracks: [farTrackRow]
        ),
        "zzz": results(),
        farAlbum: results(albums: [albumResult(farAlbum)]),
        farTrack: results(tracks: [farTrackRow]),
        importResult: results(albums: [albumResult(importResult)]),
        guest.name: results(albums: [albumResult(topAlbum)], artists: [guest]),
        "Composer 01": results(composers: [people.composers[0]]),
        "Work 01": results(works: [people.works[0].work]),
    ]

    static func album(_ title: String) -> FakeAlbumPage {
        guard let page = albums.first(where: { $0.album.title == title }) else {
            preconditionFailure(
                "The search test library has no album named \(title)."
            )
        }
        return page
    }

    private static func albumResult(_ title: String) -> BridgeAlbumSearchResult
    {
        let album = album(title).album
        return BridgeAlbumSearchResult(
            id: album.id,
            title: album.title,
            year: album.year,
            artistLine: album.artistLine,
            cover: album.cover
        )
    }

    private static func results(
        albums: [BridgeAlbumSearchResult] = [],
        artists: [BridgeArtistSummary] = [],
        tracks: [BridgeListedTrack] = [],
        composers: [BridgeComposerSummary] = [],
        works: [BridgeWorkSummary] = []
    ) -> BridgeSearchResults {
        BridgeSearchResults(
            albums: albums,
            artists: artists,
            tracks: tracks,
            composers: composers,
            works: works,
            found: !albums.isEmpty || !artists.isEmpty || !tracks.isEmpty
                || !composers.isEmpty || !works.isEmpty,
            sectionCounts: .init(
                albums: UInt64(albums.count),
                artists: UInt64(artists.count),
                tracks: UInt64(tracks.count),
                composers: UInt64(composers.count),
                works: UInt64(works.count)
            )
        )
    }
}
