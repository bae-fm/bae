#if DEBUG
    import BaeKit

    extension FakePlaylistState {
        /// A listed track of the fake core's library.
        public static func listedTrack(
            id: String,
            title: String,
            artist: String = "Wilder Fenn"
        ) -> BridgeListedTrack {
            BridgeListedTrack(
                trackId: id,
                display: BridgeTrackDisplay(
                    title: title,
                    artistLine: .named(artist),
                    albumId: FakeAlbumPage.twelveDiscsId,
                    releaseId: "\(FakeAlbumPage.twelveDiscsId)-release",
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
                rating: .hidden
            )
        }

        public static let harborLights = listedTrack(
            id: "harbor-lights",
            title: "Harbor Lights"
        )
        public static let secondFloor = listedTrack(
            id: "second-floor",
            title: "Second Floor"
        )
        public static let lastExit = listedTrack(
            id: "last-exit",
            title: "Last Exit"
        )
        /// The first track of `FakeAlbumPage.twelveDiscs`.
        public static let firstDiscTrack = listedTrack(
            id: "\(FakeAlbumPage.twelveDiscsId)-1-1",
            title: "Track 1-01"
        )

        public static let nightDriveId = "night-drive"
        public static let toEditId = "playlist-to-edit"
        public static let sharedMixId = "shared-mix"

        /// The person's playlists Night Drive, of three entries, and Playlist
        /// To Edit, of none, and Shared Mix, which another person made.
        public static func household() -> FakePlaylistState {
            FakePlaylistState(
                playlists: [
                    Playlist(
                        id: nightDriveId,
                        name: "Night Drive",
                        entries: [harborLights, secondFloor, lastExit]
                            .map {
                                Entry(
                                    positionId: "\(nightDriveId)-\($0.trackId)",
                                    track: $0
                                )
                            }
                    ),
                    Playlist(id: toEditId, name: "Playlist To Edit"),
                    Playlist(
                        id: sharedMixId,
                        name: "Shared Mix",
                        sharing: .household,
                        yours: false,
                        entries: [
                            Entry(
                                positionId: "\(sharedMixId)-1",
                                track: harborLights
                            )
                        ]
                    ),
                ],
                tracks: [harborLights, secondFloor, lastExit, firstDiscTrack]
            )
        }
    }
#endif
