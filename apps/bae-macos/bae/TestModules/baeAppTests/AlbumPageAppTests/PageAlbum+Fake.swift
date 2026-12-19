import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation

@testable import Fixtures
@testable import MacServices
@testable import baeAppHost
@testable import baeGridTestSupport
@testable import baeTestSupport

/// The album page's album over a fake core, with the names the bundle's
/// library gives it: two releases, a work that the first track performs, the
/// work's composer, Details and the files the Storage sheet lists.
extension PageAlbum {
    static let albumId = "album-30"
    static let otherReleaseId = "release-30-other"
    /// The first release's tracks, in order.
    static let tracks = (1...4).map { "\(title) Track \($0)" }
    static let releaseId = "release-30"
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
    static func open(_ body: (HarnessWindow) async throws -> Void)
        async throws
    {
        try await AlbumPageScreen.open(albumId: albumId, handle: fake(), body)
    }

    /// A fake core whose library holds the album and its two releases.
    @MainActor
    static func fake() -> FakeAppHandle {
        let pages = [page(shown: 0), page(shown: 1)]
        return FakeAppHandle(
            albumRows: [pages[0].appearance],
            albumPages: pages,
            coverBytes: FakeAlbumPage.runCover,
            transfers: .init(suggestedNames: [
                "\(album.primaryReleaseId)-track-1": "01 \(track)"
            ]),
            playlists: FakePlaylistState()
        )
    }

    private static let album = makeBridgeAlbum(
        id: albumId,
        title: title,
        artistNames: artist,
        primaryReleaseId: "release-30"
    )

    private static let releases = [
        makeBridgeRelease(id: album.primaryReleaseId, albumId: albumId),
        makeBridgeRelease(
            id: otherReleaseId,
            albumId: albumId,
            displayName: "Release Two"
        ),
    ]

    /// The page as its reads answer it while it shows release `shown`.
    private static func page(shown: Int) -> FakeAlbumPage {
        let release = releases[shown]
        let titles = shown == 0 ? tracks : ["\(title) Other 1"]
        let trackList = titles.enumerated()
            .map { index, title in
                BridgeTrack(
                    id: "\(release.id)-track-\(index + 1)",
                    title: title,
                    durationClock: .length(ms: 180_000),
                    displayArtist: nil,
                    positionText: "\(index + 1)",
                    rating: .stars(mine: nil)
                )
            }
        let choices = releases.map {
            BridgeReleaseChoice(id: $0.id, name: $0.name)
        }
        return FakeAlbumPage(
            page: AlbumPageValue(
                head: BridgeAlbumHead(
                    album: album,
                    rating: .stars(mine: nil, raters: nil)
                ),
                choices: BridgeAlbumReleaseChoices(
                    releases: choices,
                    shownReleaseIndex: UInt32(shown),
                    shownReleaseCanBecomePrimary: shown != 0,
                    showsReleaseChoices: true
                ),
                release: release,
                trackList: BridgeAlbumTrackList(
                    trackGroups: [
                        BridgeTrackGroup(
                            heading: nil,
                            tracks: trackList,
                            totalDuration: nil,
                            secondColumnStart: PreviewData.secondColumnStart(
                                trackList
                            )
                        )
                    ],
                    revealedItemIndex: nil
                )
            ),
            details: details(of: release),
            credits: shown == 0
                ? [trackList[0].id: credits(of: trackList[0])] : [:],
            files: PreviewData.previewReleaseFiles
        )
    }

    /// The work the first track performs, with its composer.
    private static let performed = BridgeCreditsSection.works(
        heading: .work,
        works: [
            BridgeDetailsWork(
                workId: "work-title",
                title: work,
                depth: 0,
                pageWorkId: "work-title",
                composers: BridgePeopleLine(
                    people: [
                        BridgeNameLink(
                            name: composer,
                            link: .artist(id: "composer"),
                            picture: nil
                        )
                    ]
                ),
                tracks: nil
            )
        ]
    )

    private static func details(of release: BridgeRelease)
        -> BridgeReleaseDetails
    {
        BridgeReleaseDetails(
            albumId: albumId,
            title: title,
            artistLine: album.artistLine,
            cover: nil,
            head: BridgeReleaseHead(
                year: nil,
                edition: nil,
                phoneEdition: nil,
                copy: nil,
                audio: nil,
                catalogs: nil
            ),
            creditSections: [performed]
        )
    }

    private static func credits(of track: BridgeTrack) -> BridgeTrackCredits {
        BridgeTrackCredits(
            trackId: track.id,
            title: track.title,
            positionText: track.positionText,
            sections: [performed]
        )
    }
}
