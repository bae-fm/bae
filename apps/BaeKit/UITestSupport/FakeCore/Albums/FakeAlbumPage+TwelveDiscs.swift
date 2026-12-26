#if DEBUG
    import BaeKit

    extension FakeAlbumPage {
        /// The tracks on each of the twelve discs of `twelveDiscs`.
        public static let twelveDiscTrackCounts = [
            16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13,
        ]

        /// The id of `twelveDiscs`.
        public static let twelveDiscsId = "twelve-discs"

        public static let twelveDiscsFirstTrack = BridgeListedTrack(
            trackId: "\(twelveDiscsId)-1-1",
            display: BridgeTrackDisplay(
                title: "Track 1-01",
                artistLine: .named("Wilder Fenn"),
                albumId: twelveDiscsId,
                releaseId: "\(twelveDiscsId)-release",
                albumTitle: "Twelve Discs",
                coverImage: nil
            ),
            durationClock: BridgeDurationClock(
                negative: false,
                hours: nil,
                minutes: 3,
                seconds: 20
            ),
            durationMs: 200_000,
            rating: .stars(mine: nil)
        )

        /// The album of twelve discs and 147 tracks that the run library holds
        /// (apps/bae-ios/hosted-tests-library.py): Twelve Discs by Wilder Fenn,
        /// its tracks named "Track 1-01" to "Track 12-13", one group for each
        /// disc.
        public static let twelveDiscs: FakeAlbumPage = {
            let album = BridgeAlbum(
                id: twelveDiscsId,
                title: "Twelve Discs",
                year: 2001,
                isCompilation: false,
                artistLine: .named("Wilder Fenn"),
                primaryReleaseId: "\(twelveDiscsId)-release",
                cover: nil
            )
            let release = BridgeRelease(
                id: album.primaryReleaseId,
                albumId: album.id,
                name: .named(name: "Twelve Discs"),
                editionTerms: [],
                mediaTerms: [],
                pressingDetails: [],
                galleryItemCount: 0,
                playability: .playable,
                offersPlayback: true,
                totalDuration: .hoursAndMinutes(hours: 8, minutes: 12),
                cover: nil,
                discogsPage: nil
            )
            let groups = twelveDiscTrackCounts.enumerated()
                .map { index, count in
                    let disc = index + 1
                    return BridgeTrackGroup(
                        heading: .disc(disc: UInt32(disc)),
                        tracks: (1...count)
                            .map { number in
                                BridgeTrack(
                                    id: "\(twelveDiscsId)-\(disc)-\(number)",
                                    title:
                                        "Track \(disc)-\(String(format: "%02d", number))",
                                    durationClock: BridgeDurationClock(
                                        negative: false,
                                        hours: nil,
                                        minutes: 3,
                                        seconds: 20
                                    ),
                                    displayArtist: nil,
                                    positionText: "\(number)",
                                    rating: .stars(mine: nil),
                                    current: nil
                                )
                            },
                        totalDuration: nil,
                        secondColumnStart: nil
                    )
                }
            return FakeAlbumPage(
                album: album,
                release: release,
                trackGroups: groups
            )
        }()
    }
#endif
