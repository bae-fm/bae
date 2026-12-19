import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import MacServices
@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The album page's library has one album with two releases, a credited work,
/// and two editable playlists. Each window starts with its own copy.
@MainActor
enum WindowAlbum {
    static let title = "Album 30"
    static let artist = "Artist"
    static let artistId = "person-artist"
    static let work = "Work Title"
    static let workId = "work-album-30"
    static let composer = "Composer"
    static let albumId = "album-30"
    static let releaseId = "release-30"
    static let otherReleaseId = "release-30-other"
    static let rowPlaylistId = "row-playlist"
    static let pickedPlaylistId = "picked-playlist"

    private static let grid = Array(FakeAlbumPage.runLibrary().prefix(12))

    static let tracks = (1...4).map { "\(title) Track \($0)" }
    static var track: String { tracks[0] }
    static let otherTrack = "Album 30 Other 1"

    static func trackId(_ index: Int) -> String { "track-30-\(index + 1)" }

    static func request(release: String) -> BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: release,
            trackId: nil
        )
    }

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
        _ body: (GridWindow, FakeApp) async throws -> Void
    ) async throws {
        let pages = releases(
            order: [releaseId, otherReleaseId],
            rating: rating,
            trackRating: trackRating
        )
        let albums = grid.map {
            $0.album.id == albumId ? pages[0] : $0
        }
        let cover = try #require(pages[0].release.cover)
        let readGallery:
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery = {
                _ in
                gallery(cover: cover)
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
            playlists: FakePlaylistState(
                playlists: [
                    .init(id: rowPlaylistId, name: "Row Playlist"),
                    .init(id: pickedPlaylistId, name: "Picked Playlist"),
                ],
                tracks: listedTracks
            ),
            playAnswer: playAnswer,
            prepare: seed
        ) { app in
            try await GridWindow.open(.landscape, on: app) { run in
                try await body(run, app)
            }
        }
    }

    static func releases(
        order: [String],
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        trackRating: BridgeTrackRating = .stars(mine: nil)
    ) -> [FakeAlbumPage] {
        let base = FakeAlbumPage.album(number: 30, tracks: tracks.count)
        var album = base.album
        album.artistLine = BridgeCreditLine(
            names: [.init(name: artist, join: nil, link: .artist(id: artistId))]
        )
        album.primaryReleaseId = order[0]
        let choices = order.map { id in
            BridgeReleaseChoice(
                id: id,
                name: .named(
                    name: id == releaseId ? "First edition" : "Second edition"
                )
            )
        }
        return choices.enumerated()
            .map { index, choice in
                var release = base.release
                release.id = choice.id
                release.name = choice.name
                release.galleryItemCount = 1
                var list = base.page.trackList
                for row in list.trackGroups[0].tracks.indices {
                    list.trackGroups[0].tracks[row].rating = trackRating
                    if choice.id == otherReleaseId {
                        list.trackGroups[0].tracks[row].id += "-other"
                        list.trackGroups[0].tracks[row].title =
                            "\(title) Other \(row + 1)"
                    }
                }
                return FakeAlbumPage(
                    page: AlbumPageValue(
                        head: BridgeAlbumHead(album: album, rating: rating),
                        choices: BridgeAlbumReleaseChoices(
                            releases: choices,
                            shownReleaseIndex: UInt32(index),
                            shownReleaseCanBecomePrimary: index != 0,
                            showsReleaseChoices: choices.count > 1
                        ),
                        release: release,
                        trackList: list
                    ),
                    details: details(of: album),
                    credits: [
                        list.trackGroups[0].tracks[0].id: credits(
                            of: list.trackGroups[0].tracks[0]
                        )
                    ],
                    files: [audioFile]
                )
            }
    }

    private static let people = FakePeopleState(
        persons: [
            FakePerson(
                head: BridgePersonHead(
                    personId: artistId,
                    name: artist,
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
                    id: workId,
                    title: work,
                    composer: composer
                )
            )
        ]
    )

    static let listedTracks = tracks.enumerated()
        .map { index, title in
            BridgeListedTrack(
                trackId: trackId(index),
                display: BridgeTrackDisplay(
                    title: title,
                    artistLine: .named(artist),
                    albumId: albumId,
                    releaseId: releaseId,
                    albumTitle: Self.title,
                    coverImage: nil
                ),
                durationClock: .length(ms: FakeAlbumPage.runTrackDurationMs),
                durationMs: FakeAlbumPage.runTrackDurationMs,
                rating: .stars(mine: nil)
            )
        }

}

extension WindowAlbum {
    private static let audioFile = BridgeFile(
        id: "track-file",
        originalFilename: "track-1.wav",
        name: "track-1.wav",
        folder: nil,
        kind: .audio(format: "WAV"),
        fileSize: 5_292_044,
        contentType: "audio/wav",
        isImage: false,
        audioFormat: PreviewData.previewReleaseAudioFormat
    )

    private static let workCredit = BridgeDetailsWork(
        workId: workId,
        title: work,
        depth: 0,
        pageWorkId: workId,
        composers: BridgePeopleLine(
            people: [
                .init(
                    name: composer,
                    link: .artist(id: "person-composer"),
                    picture: nil
                )
            ]
        ),
        tracks: nil
    )

    private static func details(of album: BridgeAlbum) -> BridgeReleaseDetails {
        BridgeReleaseDetails(
            albumId: album.id,
            title: album.title,
            artistLine: album.artistLine,
            cover: album.cover,
            head: BridgeReleaseHead(
                year: album.year,
                edition: nil,
                phoneEdition: nil,
                copy: nil,
                audio: .uniform(
                    descriptor: .init(
                        layout: .file,
                        format: PreviewData.previewReleaseAudioFormat
                    )
                ),
                catalogs: []
            ),
            creditSections: [.works(heading: .works, works: [workCredit])]
        )
    }

    private static func credits(of track: BridgeTrack) -> BridgeTrackCredits {
        BridgeTrackCredits(
            trackId: track.id,
            title: track.title,
            positionText: track.positionText,
            sections: [.works(heading: .work, works: [workCredit])]
        )
    }

    nonisolated private static func gallery(
        cover: BridgeImageRef
    ) -> BridgeReleaseGallery {
        let picture = BridgeReleasePicture(
            key: .saved,
            image: .library(image: cover),
            name: .cover,
            selection: nil,
            isCover: true
        )
        return BridgeReleaseGallery(
            groups: [
                .init(
                    kind: .cover,
                    count: 1,
                    waiting: false,
                    pictures: [picture]
                )
            ],
            pending: [],
            catalogLinked: false,
            waiting: false,
            cover: picture.key,
            showsStrip: false,
            shown: .init(
                picture: picture,
                group: .cover,
                position: 0,
                total: 1,
                neighbours: nil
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
