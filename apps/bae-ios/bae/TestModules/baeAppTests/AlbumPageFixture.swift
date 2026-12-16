import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore

enum AlbumPageFixture {
    static let album = BridgeAlbum(
        id: "lantern-survey",
        title: "Lantern Survey",
        year: 2009,
        isCompilation: false,
        artistLine: .named("Ternlow Quartet"),
        primaryReleaseId: "studio-pressing",
        cover: nil
    )
    static let trackTitle = "North Marker"
    static let trackId = "north-marker"
    static let alternateRelease = "field-pressing"
    static let artistId = "naeva-stren"
    static let artistName = "Naeva Stren"
    static let work = BridgeWorkSummary(
        workId: "survey-suite",
        title: "Survey Suite",
        composerNames: artistName,
        representativeCover: nil
    )
    static let part = BridgeWorkSummary(
        workId: "survey-return",
        title: "Return Traverse",
        composerNames: artistName,
        representativeCover: nil
    )

    static let workPage = WorkPageValue(
        work: work,
        parts: [part],
        releases: [],
        tracks: [],
        sections: BridgeWorkSections(childWorkCount: 1, releaseCount: 0, trackCount: 0)
    )

    static let creditPerson = FakePerson(
        head: BridgePersonHead(
            personId: artistId,
            name: artistName,
            picture: nil,
            alsoKnownAs: nil,
            linked: [],
            unlinked: []
        ),
        shownText: BridgePersonShownText(bio: nil, links: []),
        sections: []
    )

    static let edition = BridgeFactLine(
        separator: .verbatim(text: ", "),
        terms: [.worded(label: .verbatim(text: "Numbered pressing"))]
    )

    static func page(
        rating: BridgeAlbumRating = .stars(mine: nil, raters: nil),
        storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
        playability: BridgeReleasePlayability = .playable,
        multipleReleases: Bool = false,
        alternate: Bool = false,
        cover: BridgeImageRef? = nil,
        extended: Bool = false
    ) -> FakeAlbumPage {
        let release = BridgeRelease(
            id: alternate ? alternateRelease : album.primaryReleaseId,
            albumId: album.id,
            name: .named(name: alternate ? "Field pressing" : "Studio pressing"),
            editionTerms: [],
            mediaTerms: [],
            pressingDetails: [],
            galleryItemCount: cover == nil ? 0 : 2,
            playability: playability,
            offersPlayback: playability == .playable,
            totalDuration: .minutesOnly(minutes: 6),
            cover: cover
        )
        let primary = BridgeReleaseChoice(
            id: album.primaryReleaseId,
            name: .named(name: "Studio pressing")
        )
        let second = BridgeReleaseChoice(id: alternateRelease, name: .named(name: "Field pressing"))
        let firstTracks = [
            track(
                id: alternate ? "further-marker" : trackId,
                title: alternate ? "Further Marker" : trackTitle,
                position: "1"
            ),
            track(id: "return-marker", title: "Return Marker", position: "2"),
        ]
        let laterTracks =
            extended
            ? (3...20)
                .map {
                    track(id: "marker-\($0)", title: "Marker \($0)", position: "\($0)")
                } : []
        return FakeAlbumPage(
            page: AlbumPageValue(
                head: BridgeAlbumHead(album: album, rating: rating),
                choices: BridgeAlbumReleaseChoices(
                    releases: multipleReleases ? [primary, second] : [primary],
                    shownReleaseIndex: alternate ? 1 : 0,
                    shownReleaseCanBecomePrimary: alternate,
                    showsReleaseChoices: multipleReleases
                ),
                release: release,
                trackList: BridgeAlbumTrackList(
                    trackGroups: [
                        BridgeTrackGroup(
                            heading: nil,
                            tracks: firstTracks + laterTracks,
                            totalDuration: nil,
                            secondColumnStart: nil
                        )
                    ],
                    revealedItemIndex: nil
                )
            ),
            storage: storage,
            details: details,
            credits: [
                trackId: BridgeTrackCredits(
                    trackId: trackId,
                    title: trackTitle,
                    positionText: "1",
                    sections: [.musicians(credits: [credit])]
                )
            ]
        )
    }

    private static let credit = BridgeDetailsCredit(
        role: .word("Piano"),
        people: [BridgeNameLink(name: artistName, link: .artist(id: artistId), picture: nil)],
        picture: nil,
        tracks: nil
    )

    private static let details = BridgeReleaseDetails(
        albumId: album.id,
        title: album.title,
        artistLine: album.artistLine,
        cover: nil,
        head: BridgeReleaseHead(
            year: nil,
            edition: edition,
            phoneEdition: edition,
            copy: nil,
            audio: nil,
            catalogs: []
        ),
        creditSections: [
            .musicians(credits: [credit]),
            .works(
                heading: .works,
                works: [
                    BridgeDetailsWork(
                        workId: "survey-outward",
                        title: "Outward Traverse",
                        depth: 1,
                        pageWorkId: work.workId,
                        composers: nil,
                        tracks: nil
                    )
                ]
            ),
        ]
    )

    private static func track(id: String, title: String, position: String) -> BridgeTrack {
        BridgeTrack(
            id: id,
            title: title,
            durationClock: BridgeDurationClock(negative: false, hours: nil, minutes: 3, seconds: 0),
            displayArtist: nil,
            positionText: position,
            rating: .stars(mine: nil)
        )
    }

    static let playing = playing(trackId, title: trackTitle)
    static let playingReturnMarker = playing("return-marker", title: "Return Marker")

    private static func playing(_ id: String, title: String) -> BridgePlaybackValues {
        BridgePlaybackValues(
            state: .playing(
                track: BridgeNowPlayingTrack(
                    track: BridgePlayingTrack(trackId: id, durationMs: 180_000),
                    display: .library(
                        track: BridgeListedTrack(
                            trackId: id,
                            display: BridgeTrackDisplay(
                                title: title,
                                artistLine: album.artistLine,
                                albumId: album.id,
                                releaseId: album.primaryReleaseId,
                                albumTitle: album.title,
                                coverImage: nil
                            ),
                            durationClock: BridgeDurationClock(
                                negative: false,
                                hours: nil,
                                minutes: 3,
                                seconds: 0
                            ),
                            durationMs: 180_000,
                            rating: .stars(mine: nil)
                        )
                    )
                )
            ),
            volume: 1,
            isMuted: false,
            remote: .local,
            failure: nil
        )
    }

    static func storage(
        _ status: BridgeReleaseDownloadStatus,
        actions: [BridgeReleaseStorageAction] = [],
        pinned: Bool = false
    ) -> BridgeReleaseStorageBand {
        let showsStatus: Bool
        switch status {
        case .available, .downloaded: showsStatus = false
        case .queued, .failed, .downloading: showsStatus = true
        }
        return BridgeReleaseStorageBand(
            storageState: .inStorage(pinned: pinned),
            storageActions: actions,
            upload: nil,
            transitioning: false,
            unplayableLine: nil,
            showsTransferLines: showsStatus,
            downloadStatus: status,
            moveToThisDevice: nil
        )
    }
}
