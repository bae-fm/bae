#if DEBUG
    import BaeKit

    /// The playback states the player's tests give the fake core, as core
    /// sends them: a track of the library, the values and the queue status
    /// around it, and queue rows.
    public enum FakePlaybackState {
        /// The album the tracks below belong to, and its artist.
        public static let album = "Quiet Album"
        public static let artist = "Fake Artist"

        /// The library's track `title` with its length in milliseconds.
        public static func track(
            _ title: String,
            durationMs: UInt64 = 200_000
        ) -> BridgeNowPlayingTrack {
            BridgeNowPlayingTrack(
                track: BridgePlayingTrack(
                    trackId: id(title),
                    durationMs: durationMs
                ),
                display: .library(track: listed(title, durationMs: durationMs))
            )
        }

        /// The playback line standing `positionMs` into `track`.
        public static func timeline(
            of track: BridgeNowPlayingTrack,
            positionMs: UInt64 = 30_000
        ) -> BridgePlaybackTimeline {
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: track.track.trackId,
                    positionMs: Int64(positionMs),
                    durationMs: track.track.durationMs,
                    moving: false,
                    atMs: 0,
                    seeks: 0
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

        private static func listed(
            _ title: String,
            durationMs: UInt64 = 200_000
        ) -> BridgeListedTrack {
            BridgeListedTrack(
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

    extension BridgePlaybackValues {
        /// Playback on `track`, at full volume on this device.
        public static func fakePlaying(_ track: BridgeNowPlayingTrack)
            -> BridgePlaybackValues
        {
            BridgePlaybackValues(
                state: .playing(track: track),
                volume: 1,
                isMuted: false,
                remote: .local,
                failure: nil
            )
        }

        /// Playback paused on `track`, at full volume on this device.
        public static func fakePaused(_ track: BridgeNowPlayingTrack)
            -> BridgePlaybackValues
        {
            BridgePlaybackValues(
                state: .paused(track: track, reason: .manual),
                volume: 1,
                isMuted: false,
                remote: .local,
                failure: nil
            )
        }
    }

    extension BridgeQueueStatus {
        /// The queue's status with `upNextCount` tracks in Up next, and the
        /// release playing as its context when `hasContext`.
        public static func fake(
            upNextCount: UInt32 = 0,
            hasContext: Bool = false,
            repeatMode: BridgeRepeatMode = .off,
            shuffled: Bool = false
        ) -> BridgeQueueStatus {
            BridgeQueueStatus(
                context: hasContext
                    ? BridgePlaybackContext(kind: .release, sourceTitle: nil)
                    : nil,
                shuffled: shuffled,
                repeatMode: repeatMode,
                hasNext: hasContext || upNextCount > 0,
                hasPrevious: false,
                upNextCount: upNextCount,
                isEmpty: !hasContext && upNextCount == 0
            )
        }
    }
#endif
