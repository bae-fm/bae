#if DEBUG
    import BaeKit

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
#endif
