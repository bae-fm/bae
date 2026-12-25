#if DEBUG
    import BaeKit

    extension BridgeNowPlayingTrack {
        /// The now-playing track that core reports for the library track
        /// `listed`.
        public static func fake(_ listed: BridgeListedTrack)
            -> BridgeNowPlayingTrack
        {
            .fake(listed, shows: .library(track: listed))
        }

        /// The playing track `listed`, of which core reports `shows`.
        public static func fake(
            _ listed: BridgeListedTrack,
            shows: BridgeNowPlayingDisplay
        ) -> BridgeNowPlayingTrack {
            BridgeNowPlayingTrack(
                track: BridgePlayingTrack(
                    trackId: listed.trackId,
                    durationMs: listed.durationMs
                ),
                display: shows
            )
        }
    }

    extension BridgePlaybackValues {
        /// Playback in `state` at `volume` on this device, with no failure.
        public static func fake(
            _ state: BridgePlaybackValueState,
            volume: Float = 1
        ) -> BridgePlaybackValues {
            BridgePlaybackValues(
                state: state,
                volume: volume,
                isMuted: false,
                remote: .local,
                failure: nil
            )
        }

        /// Playback on `track`, at full volume on this device.
        public static func fakePlaying(_ track: BridgeNowPlayingTrack)
            -> BridgePlaybackValues
        {
            .fake(.playing(track: track))
        }

        /// Playback paused on `track` at the given volume on this device.
        public static func fakePaused(
            _ track: BridgeNowPlayingTrack,
            volume: Float = 1
        )
            -> BridgePlaybackValues
        {
            .fake(.paused(track: track, reason: .manual), volume: volume)
        }
    }
#endif
