#if DEBUG
    import BaeKit

    extension FakeWorkPage {
        public static let suiteId = "tidewater-suite"
        public static let ebbId = "tidewater-ebb"
        public static let flowId = "tidewater-flow"
        public static let suiteReleaseAlbumId = "paper-lanterns"

        public static let ebb = FakeWorkPage(
            work: summary(
                id: ebbId,
                title: "Tidewater: Ebb",
                composer: "Ines Harrow"
            )
        )

        public static let flow = FakeWorkPage(
            work: summary(
                id: flowId,
                title: "Tidewater: Flow",
                composer: "Ines Harrow"
            )
        )

        /// A suite with two parts, a release that performs it and one
        /// recording of it, composed by Ines Harrow.
        public static let tidewaterSuite = FakeWorkPage(
            work: summary(
                id: suiteId,
                title: "Tidewater Suite",
                composer: "Ines Harrow"
            ),
            parts: [ebb.work, flow.work],
            releases: [
                BridgeWorkReleaseSummary(
                    releaseId: "\(suiteReleaseAlbumId)-release",
                    albumId: suiteReleaseAlbumId,
                    albumTitle: "Paper Lanterns",
                    name: .named(name: "Paper Lanterns"),
                    media: [],
                    cover: nil
                )
            ],
            tracks: [
                BridgeListedTrack(
                    trackId: "tidewater-recording",
                    display: BridgeTrackDisplay(
                        title: "Tidewater Suite, full",
                        artistLine: .named("The Cold Assassins"),
                        albumId: suiteReleaseAlbumId,
                        releaseId: "\(suiteReleaseAlbumId)-release",
                        albumTitle: "Paper Lanterns",
                        coverImage: nil
                    ),
                    durationClock: BridgeDurationClock(
                        negative: false,
                        hours: nil,
                        minutes: 12,
                        seconds: 5
                    ),
                    durationMs: 725_000,
                    rating: .hidden
                )
            ]
        )
    }

    extension FakeAlbumPage {
        /// The album that performs the tidewater suite: one disc of one track.
        public static let paperLanterns: FakeAlbumPage = {
            let id = FakeWorkPage.suiteReleaseAlbumId
            let album = BridgeAlbum(
                id: id,
                title: "Paper Lanterns",
                year: 2012,
                isCompilation: false,
                artistLine: .named("The Cold Assassins"),
                primaryReleaseId: "\(id)-release",
                cover: nil
            )
            let release = BridgeRelease(
                id: album.primaryReleaseId,
                albumId: id,
                name: .named(name: "Paper Lanterns"),
                editionTerms: [],
                mediaTerms: [],
                pressingDetails: [],
                galleryItemCount: 0,
                playability: .playable,
                offersPlayback: true,
                totalDuration: .hoursAndMinutes(hours: 0, minutes: 12),
                cover: nil,
                discogsPage: nil
            )
            let group = BridgeTrackGroup(
                heading: .disc(disc: 1),
                tracks: [
                    BridgeTrack(
                        id: "tidewater-recording",
                        title: "Tidewater Suite, full",
                        durationClock: BridgeDurationClock(
                            negative: false,
                            hours: nil,
                            minutes: 12,
                            seconds: 5
                        ),
                        displayArtist: nil,
                        positionText: "1",
                        rating: .stars(mine: nil),
                        current: nil
                    )
                ],
                totalDuration: nil,
                secondColumnStart: nil
            )
            return FakeAlbumPage(
                album: album,
                release: release,
                trackGroups: [group]
            )
        }()
    }
#endif
