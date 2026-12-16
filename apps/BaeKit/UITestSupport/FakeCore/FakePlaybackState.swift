#if DEBUG
    import BaeKit

    /// The playback states the player's tests give the fake core, as core
    /// sends them: a track of the library, the values and the queue status
    /// around it, and queue rows.
    public enum FakePlaybackState {
        /// The length of every track below, in milliseconds.
        static let trackLengthMs: UInt64 = 200_000

        /// The album the tracks below belong to, and its artist.
        public static let album = "Quiet Album"
        public static let artist = "Fake Artist"

        /// The library's track `title`, `trackLengthMs` long.
        public static func track(_ title: String) -> BridgeNowPlayingTrack {
            BridgeNowPlayingTrack(
                track: BridgePlayingTrack(
                    trackId: id(title),
                    durationMs: trackLengthMs
                ),
                display: .library(track: listed(title))
            )
        }

        /// The playback line standing `positionMs` into `track`.
        public static func timeline(
            of track: BridgeNowPlayingTrack,
            positionMs: Int64
        ) -> BridgePlaybackTimeline {
            timeline(
                trackId: track.track.trackId,
                durationMs: track.track.durationMs,
                positionMs: positionMs,
                seeks: 0
            )
        }

        public static func timeline(
            trackId: String,
            durationMs: UInt64?,
            positionMs: Int64,
            seeks: UInt64
        ) -> BridgePlaybackTimeline {
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: trackId,
                    positionMs: positionMs,
                    durationMs: durationMs,
                    moving: false,
                    atMs: 0,
                    seeks: seeks
                ),
                preview: nil
            )
        }

        /// An AirPlay receiver named `name` on the network, playing nothing.
        public static func receiver(_ name: String) -> BridgeListedCastReceiver
        {
            BridgeListedCastReceiver(
                receiver: BridgeCastReceiver(
                    id: name.lowercased(),
                    name: name,
                    kind: .airPlay,
                    model: nil,
                    address: "192.0.2.5",
                    takesVolume: true
                ),
                isCasting: false
            )
        }

        /// The queue's row of the track `title`.
        public static func entry(_ title: String) -> BridgeQueueEntry {
            BridgeQueueEntry(
                entryId: "entry-\(id(title))",
                track: listed(title)
            )
        }

        private static func id(_ title: String) -> String {
            "track-\(title.lowercased().replacingOccurrences(of: " ", with: "-"))"
        }

        private static func listed(_ title: String) -> BridgeListedTrack {
            let durationMs = trackLengthMs
            return BridgeListedTrack(
                trackId: id(title),
                display: BridgeTrackDisplay(
                    title: title,
                    artistLine: .named(artist),
                    albumId: "album-quiet",
                    releaseId: "release-quiet",
                    albumTitle: album,
                    coverImage: nil
                ),
                durationClock: BridgeDurationClock(
                    negative: false,
                    hours: nil,
                    minutes: UInt32(durationMs / 60_000),
                    seconds: UInt32(durationMs / 1_000 % 60)
                ),
                durationMs: durationMs,
                rating: .hidden
            )
        }
    }
#endif
