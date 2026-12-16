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

    // The unopened albums put Album 00 below the window. Its detail is the
    // one with enough tracks to check scrolling to a track.
    static let albums: [FakeAlbumPage] =
        [
            .album(number: 39, tracks: 1, hasCover: false),
            .album(number: 38, tracks: 8, hasCover: false),
        ]
        + (1...27).reversed()
        .map {
            FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
        } + [.album(number: 0, tracks: 60, hasCover: false)]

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
        "Album 0": .fake(
            albums: [albumResult(farAlbum)],
            tracks: [farTrackRow]
        ),
        "zzz": .fake(),
        farAlbum: .fake(albums: [albumResult(farAlbum)]),
        farTrack: .fake(tracks: [farTrackRow]),
        importResult: .fake(albums: [albumResult(importResult)]),
        guest.name: .fake(albums: [albumResult(topAlbum)], artists: [guest]),
        "Composer 01": .fake(composers: [people.composers[0]]),
        "Work 01": .fake(works: [people.works[0].work]),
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
}
