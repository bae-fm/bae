import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import MacServices
@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The library of a window on the album page: the album of `PageAlbum` among
/// others, its artist and work, and two editable playlists. Each window starts
/// with its own copy.
@MainActor
enum WindowAlbum {
    static let rowPlaylistId = "row-playlist"
    static let pickedPlaylistId = "picked-playlist"

    private static let grid = Array(FakeAlbumPage.runLibrary().prefix(12))

    static func open(
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        trackRating: BridgeTrackRating = .stars(mine: nil),
        systems: BridgeRatingSystems = .init(
            albums: .stars,
            tracks: .stars,
            canChange: true
        ),
        change: FakeAlbumChange? = nil,
        playAnswer: BridgePlaybackValues? = nil,
        prepare: (FakePlayback) -> Void = { _ in },
        rowPlaylistTracks: [Int] = [],
        edit: (inout PageAlbum.Answers) -> Void = { _ in },
        debounceClock: any Clock<Duration> = ContinuousClock(),
        searchResults: [String: BridgeSearchResults] = [:],
        searchClock: any Clock<Duration> = ContinuousClock(),
        _ body: (GridWindow, FakeApp) async throws -> Void
    ) async throws {
        let pages = PageAlbum.releases(
            order: [PageAlbum.releaseId, PageAlbum.otherReleaseId],
            rating: rating,
            trackRating: trackRating,
            edit: edit
        )
        let albums = grid.map {
            $0.album.id == PageAlbum.albumId ? pages[0] : $0
        }
        let cover = try #require(pages[0].release.cover)
        let readGallery:
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery = {
                _ in
                gallery(cover: cover)
            }
        let tracks = pages[0].page.trackList.trackGroups[0].tracks
        let rowEntries = rowPlaylistTracks.map { index in
            FakePlaylistState.Entry(
                positionId: "\(rowPlaylistId)-\(index)",
                track: pages[0].listedTrack(tracks[index])
            )
        }
        func seed(_ app: FakeApp) {
            app.handle.fakeSettings.deliverRatingSystems(systems)
            prepare(app.handle.fakePlayback)
        }
        try await FakeApp.with(
            albums: albums + [pages[1]],
            people: people,
            cover: FakeAlbumPage.runCover,
            albumChange: change,
            gallery: readGallery,
            searchResults: searchResults,
            searchClock: searchClock,
            playlists: FakePlaylistState(
                playlists: [
                    .init(
                        id: rowPlaylistId,
                        name: "Row Playlist",
                        entries: rowEntries
                    ),
                    .init(id: pickedPlaylistId, name: "Picked Playlist"),
                ],
                tracks: listedTracks
            ),
            playAnswer: playAnswer,
            prepare: seed
        ) { app in
            try await GridWindow.open(
                .landscape,
                on: app,
                debounceClock: debounceClock
            ) { run in
                try await body(run, app)
            }
        }
    }

    private static let people = FakePeopleState(
        persons: [
            FakePerson(
                head: BridgePersonHead(
                    personId: PageAlbum.artistId,
                    name: PageAlbum.artist,
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: []
                )
            )
        ],
        works: [
            FakeWorkPage(
                work: FakeWorkPage.summary(
                    id: PageAlbum.workId,
                    title: PageAlbum.work,
                    composer: PageAlbum.composer
                )
            )
        ]
    )

    static let listedTracks: [BridgeListedTrack] = {
        let page = PageAlbum.releases(order: [PageAlbum.releaseId])[0]
        return page.page.trackList.trackGroups[0].tracks
            .map {
                page.listedTrack($0)
            }
    }()

    nonisolated private static func gallery(
        cover: BridgeImageRef
    ) -> BridgeReleaseGallery {
        let picture = BridgeReleasePicture(
            key: .saved,
            image: .library(image: cover),
            name: .cover,
            choice: .cover
        )
        return BridgeReleaseGallery(
            groups: [
                .init(
                    kind: .cover,
                    count: 1,
                    waiting: false,
                    discogsPage: nil,
                    pictures: [picture]
                )
            ],
            pending: [],
            catalogLinked: false,
            waiting: false,
            cover: picture.key,
            showsStrip: false,
            keepsDiscogsLine: false,
            shown: .init(
                picture: picture,
                group: .cover,
                position: 0,
                total: 1,
                neighbours: nil,
                discogsPage: nil
            )
        )
    }
}

extension GridWindow {
    /// Checks the interaction against its budget and the one call the test
    /// expects from the action (`checkInteraction`), on the window's fake.
    func checkAlbumInteraction(
        _ interaction: Interaction,
        call expected: RecordedCall,
        answer: (() async throws -> Void)? = nil,
        _ perform: () async throws -> Void
    ) async throws {
        try await checkInteraction(
            interaction,
            on: try #require(fake).line,
            call: expected,
            answer: answer,
            perform: perform
        )
    }
}
