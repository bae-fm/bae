import BaeKit
import FakeCore

@testable import baeTestSupport

/// What core answers for the work page tests: the
/// composer "Composer 01", whose page lists the work "Work 01" and its part
/// "Movement One"; the work's page, which lists the part, the release "Album
/// 05" and the recordings "Album 05 Track 1" and "Album 05 Track 2"; and the
/// album's Details and the credits of the first recording, which name the
/// work.
enum WorkPageFixture {
    static let composer = "Composer 01"
    static let work = "Work 01"
    static let part = "Movement One"
    static let album = "Album 05"
    static let recording = "Album 05 Track 1"
    static let workId = "work-01"
    static let partId = "work-01-part"
    static let composerId = "person-composer-01"

    /// The grid shows a second album so the tests can check which album opens.
    static let albums = [
        FakeAlbumPage.album(number: 6, tracks: 1, hasCover: false),
        albumPage,
    ]

    private static let albumPage = withCredits(.album(number: 5, tracks: 8))

    static let people: FakePeopleState = {
        let workSummary = summary(id: workId, title: work)
        let partSummary = summary(id: partId, title: part)
        let person = FakePerson(
            head: BridgePersonHead(
                personId: composerId,
                name: composer,
                picture: nil,
                alsoKnownAs: nil,
                linked: [],
                unlinked: [.musicBrainz, .discogs]
            ),
            sections: [
                BridgeListedSection.ofLibrary(
                    kind: .works,
                    count: 2,
                    shown: 2,
                    most: 5,
                    showsSeeAll: false
                )
            ],
            works: [
                BridgePersonWork(
                    id: 1,
                    work: workSummary,
                    part: false,
                    pageWorkId: workId
                ),
                BridgePersonWork(
                    id: 2,
                    work: partSummary,
                    part: true,
                    pageWorkId: workId
                ),
            ]
        )
        return FakePeopleState(
            persons: [person],
            works: [
                FakeWorkPage(
                    work: workSummary,
                    parts: [partSummary],
                    releases: [release],
                    tracks: recordings
                ),
                FakeWorkPage(work: partSummary),
            ]
        )
    }()

    private static func summary(id: String, title: String) -> BridgeWorkSummary
    {
        FakeWorkPage.summary(id: id, title: title, composer: composer)
    }

    private static var release: BridgeWorkReleaseSummary {
        BridgeWorkReleaseSummary(
            releaseId: albumPage.release.id,
            albumId: albumPage.album.id,
            albumTitle: album,
            name: .named(name: album),
            media: [],
            cover: nil
        )
    }

    private static var recordings: [BridgeListedTrack] {
        let page = albumPage
        return page.page.trackList.trackGroups.flatMap(\.tracks).prefix(2)
            .map { track in
                BridgeListedTrack(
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
                    rating: .hidden
                )
            }
    }

    /// `page` with the work in its Details and in the credits of the
    /// recording.
    private static func withCredits(_ page: FakeAlbumPage) -> FakeAlbumPage {
        guard
            let track = page.page.trackList.trackGroups.flatMap(\.tracks)
                .first(where: { $0.title == recording })
        else {
            preconditionFailure("\(album) has no \(recording)")
        }
        let performed = BridgeCreditsSection.works(
            heading: .work,
            works: [
                BridgeDetailsWork(
                    workId: workId,
                    title: work,
                    depth: 0,
                    page: .held(workId: workId),
                    composers: BridgePeopleLine(
                        people: [
                            BridgeNameLink(
                                name: composer,
                                link: .artist(id: composerId),
                                picture: nil
                            )
                        ]
                    ),
                    tracks: nil
                )
            ]
        )
        return FakeAlbumPage(
            page: page.page,
            storage: page.storage,
            details: BridgeReleaseDetails(
                albumId: page.album.id,
                title: page.album.title,
                artistLine: page.album.artistLine,
                cover: nil,
                head: BridgeReleaseHead(
                    year: nil,
                    edition: nil,
                    phoneEdition: nil,
                    copy: nil,
                    audio: nil,
                    catalogs: nil,
                    discogsPage: nil
                ),
                creditSections: [performed]
            ),
            credits: [
                track.id: BridgeTrackCredits(
                    trackId: track.id,
                    title: track.title,
                    positionText: track.positionText,
                    sections: [performed]
                )
            ]
        )
    }
}
