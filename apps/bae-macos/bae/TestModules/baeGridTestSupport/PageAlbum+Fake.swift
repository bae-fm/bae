import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation

@testable import Fixtures
@testable import MacServices
@testable import baeAppHost
@testable import baeTestSupport

/// The album page's album over a fake core: two releases, a work that the
/// first release's tracks perform, the work's composer, Details and the files
/// the Storage sheet lists.
extension PageAlbum {
    static let albumId = "album-30"
    static let artistId = "person-artist"
    static let workId = "work-album-30"
    static let releaseId = "release-30"
    static let otherReleaseId = "release-30-other"
    /// The first release's tracks, in order.
    static let tracks = (1...4).map { "\(title) Track \($0)" }
    /// The id of the first release's track at `index`.
    static func trackId(_ index: Int) -> String {
        "\(releaseId)-track-\(index + 1)"
    }

    /// The detail reads' request while the page shows release `release`.
    static func request(release: String?) -> BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: release,
            trackId: nil
        )
    }

    /// The file the Storage sheet lists first.
    static let fileName = PreviewData.previewReleaseFiles[0].name

    /// Opens the album's page alone over `fake()` and runs `body`.
    @MainActor
    static func open(
        storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
        change: FakeAlbumChange? = nil,
        shown: AlbumPageScreen.Shown = AlbumPageScreen.Shown(),
        playlists: FakePlaylistState = FakePlaylistState(),
        pages: [FakeAlbumPage]? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await AlbumPageScreen.open(
            albumId: albumId,
            handle: fake(
                storage: storage,
                change: change,
                playlists: playlists,
                pages: pages
            ),
            debounceClock: debounceClock,
            shown: shown,
            body
        )
    }

    /// A fake core whose library holds the album and its two releases.
    @MainActor
    static func fake(
        storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
        change: FakeAlbumChange? = nil,
        playlists: FakePlaylistState = FakePlaylistState(),
        pages: [FakeAlbumPage]? = nil
    ) -> FakeAppHandle {
        let pages = pages ?? releases(storage: storage)
        return FakeAppHandle(
            albumRows: [pages[0].appearance],
            albumPages: pages,
            coverBytes: FakeAlbumPage.runCover,
            albumChange: change,
            transfers: .init(suggestedNames: [
                trackId(0): "01 \(track)"
            ]),
            playlists: playlists
        )
    }

    /// What the reads of the page answer for one release, which a test
    /// edits to give the page another state.
    struct Answers {
        var album: BridgeAlbum
        var release: BridgeRelease
        var trackList: BridgeAlbumTrackList
        var details: BridgeReleaseDetails
    }

    /// The album's page as its reads answer it while it shows each release,
    /// in `order`, whose first is the primary release, after `edit`.
    @MainActor
    static func releases(
        order: [String] = [releaseId, otherReleaseId],
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        trackRating: BridgeTrackRating = .stars(mine: nil),
        storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
        edit: (inout Answers) -> Void = { _ in }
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
                ),
                holdsCurrentTrack: false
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
                    list.trackGroups[0].tracks[row].id =
                        "\(choice.id)-track-\(row + 1)"
                    list.trackGroups[0].tracks[row].rating = trackRating
                    if choice.id == otherReleaseId {
                        list.trackGroups[0].tracks[row].title =
                            "\(title) Other \(row + 1)"
                    }
                }
                var answers = Answers(
                    album: album,
                    release: release,
                    trackList: list,
                    details: details(of: album)
                )
                edit(&answers)
                let firstTrack = answers.trackList.trackGroups[0].tracks[0]
                return FakeAlbumPage(
                    page: AlbumPageValue(
                        head: BridgeAlbumHead(
                            album: answers.album,
                            rating: rating
                        ),
                        choices: BridgeAlbumReleaseChoices(
                            releases: choices,
                            shownReleaseIndex: UInt32(index),
                            shownReleaseCanBecomePrimary: index != 0,
                            showsReleaseChoices: choices.count > 1
                        ),
                        release: answers.release,
                        trackList: answers.trackList
                    ),
                    storage: storage,
                    details: answers.details,
                    credits: [firstTrack.id: credits(of: firstTrack)],
                    files: PreviewData.previewReleaseFiles
                )
            }
    }

    private static let workCredit = BridgeDetailsWork(
        workId: workId,
        title: work,
        depth: 0,
        page: .held(workId: workId),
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
                catalogs: [],
                discogsPage: nil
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
}

extension PageAlbum.Answers {
    /// Lists `count` tracks of three minutes on one side, "Track Title 1" and
    /// on, in place of the release's tracks. A long side splits into two
    /// columns.
    mutating func listTracks(_ count: Int) {
        let first = trackList.trackGroups[0].tracks[0]
        let tracks = (1...count)
            .map { number in
                var track = first
                track.id = "\(release.id)-track-\(number)"
                track.title = "Track Title \(number)"
                track.positionText = "\(number)"
                track.durationClock = .length(ms: 180_000)
                return track
            }
        trackList.trackGroups[0].tracks = tracks
        trackList.trackGroups[0].secondColumnStart =
            PreviewData.secondColumnStart(tracks)
    }
}
