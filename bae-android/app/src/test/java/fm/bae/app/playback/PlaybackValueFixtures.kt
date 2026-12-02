package fm.bae.app.playback

import fm.bae.app.creditLineNamed
import uniffi.bae_bridge.BridgeDurationClock
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeListedTrack
import uniffi.bae_bridge.BridgeLoadingTrack
import uniffi.bae_bridge.BridgeMediaControlPlayback
import uniffi.bae_bridge.BridgeNowPlayingDisplay
import uniffi.bae_bridge.BridgeNowPlayingTrack
import uniffi.bae_bridge.BridgePlaybackErrorReason
import uniffi.bae_bridge.BridgePlaybackPauseReason
import uniffi.bae_bridge.BridgePlaybackTimeline
import uniffi.bae_bridge.BridgePlaybackValueState
import uniffi.bae_bridge.BridgePlaybackValues
import uniffi.bae_bridge.BridgePlayingTrack
import uniffi.bae_bridge.BridgePreviewState
import uniffi.bae_bridge.BridgeRepeatMode
import uniffi.bae_bridge.BridgeTimelinePoint
import uniffi.bae_bridge.BridgeTrackDisplay
import uniffi.bae_bridge.BridgeTrackRating

internal fun playbackValues(
    state: BridgePlaybackValueState,
    volume: Float = 1f,
    isMuted: Boolean = false,
    repeatMode: BridgeRepeatMode = BridgeRepeatMode.OFF,
    failure: BridgePlaybackErrorReason? = null,
): BridgePlaybackValues =
    BridgePlaybackValues(
        state = state,
        volume = volume,
        isMuted = isMuted,
        repeatMode = repeatMode,
        remote = uniffi.bae_bridge.BridgeRemotePlayback.Local,
        preview = BridgePreviewState.Idle,
        mediaControl = BridgeMediaControlPlayback.Library,
        failure = failure,
    )

/** A timeline holding [library]'s line; the preview's is not read on Android. */
internal fun timeline(library: BridgeTimelinePoint?): BridgePlaybackTimeline =
    BridgePlaybackTimeline(
        library = library,
        preview = null,
    )

/** What the library shows of a track it holds. */
internal fun libraryDisplay(
    trackId: String = "track-1",
    title: String = "Track Title",
    artistNames: String = "Artist Name",
    albumId: String = "album-1",
    releaseId: String = "release-1",
    albumTitle: String = "Album Title",
    coverImage: BridgeImageRef? = null,
) = BridgeNowPlayingDisplay.Library(
    BridgeListedTrack(
        trackId = trackId,
        display =
            BridgeTrackDisplay(
                title = title,
                artistLine = creditLineNamed(artistNames),
                albumId = albumId,
                releaseId = releaseId,
                albumTitle = albumTitle,
                coverImage = coverImage,
            ),
        durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 0u, seconds = 0u),
        rating = BridgeTrackRating.Hidden,
    ),
)

internal fun nowPlayingTrack(
    trackId: String = "track-1",
    title: String = "Track Title",
    artistNames: String = "Artist Name",
    albumId: String = "album-1",
    releaseId: String = "release-1",
    albumTitle: String = "Album Title",
    coverImage: BridgeImageRef? = null,
    durationMs: ULong? = 180_000uL,
) = BridgeNowPlayingTrack(
    track = BridgePlayingTrack(trackId = trackId, durationMs = durationMs),
    display = libraryDisplay(trackId, title, artistNames, albumId, releaseId, albumTitle, coverImage),
)

/** [trackId] playing after the library stopped holding it. */
internal fun removedPlayingState(
    trackId: String = "track-1",
    durationMs: ULong? = 180_000uL,
) = BridgePlaybackValueState.Playing(
    BridgeNowPlayingTrack(
        track = BridgePlayingTrack(trackId = trackId, durationMs = durationMs),
        display = BridgeNowPlayingDisplay.Removed,
    ),
)

internal fun playingState(
    trackId: String = "track-1",
    title: String = "Track Title",
    artistNames: String = "Artist Name",
    albumId: String = "album-1",
    releaseId: String = "release-1",
    albumTitle: String = "Album Title",
    coverImage: BridgeImageRef? = null,
    durationMs: ULong? = 180_000uL,
) = BridgePlaybackValueState.Playing(
    nowPlayingTrack(trackId, title, artistNames, albumId, releaseId, albumTitle, coverImage, durationMs),
)

internal fun pausedState(
    trackId: String = "track-1",
    title: String = "Track Title",
    artistNames: String = "Artist Name",
    albumId: String = "album-1",
    releaseId: String = "release-1",
    albumTitle: String = "Album Title",
    coverImage: BridgeImageRef? = null,
    durationMs: ULong? = 180_000uL,
    reason: BridgePlaybackPauseReason = BridgePlaybackPauseReason.Manual,
) = BridgePlaybackValueState.Paused(
    nowPlayingTrack(trackId, title, artistNames, albumId, releaseId, albumTitle, coverImage, durationMs),
    reason,
)

/** A load of [trackId] that playback has yet to prepare, showing [title]. */
internal fun loadingState(
    trackId: String,
    title: String = "Track Title",
    waitsOnStorage: Boolean = false,
) = BridgePlaybackValueState.Loading(
    BridgeLoadingTrack.Unprepared(trackId, libraryDisplay(trackId = trackId, title = title)),
    waitsOnStorage,
)

internal fun loadingState(
    prepared: BridgeNowPlayingTrack,
    waitsOnStorage: Boolean = false,
) = BridgePlaybackValueState.Loading(BridgeLoadingTrack.Prepared(prepared), waitsOnStorage)

internal fun BaeCorePlayer.applyPlaybackState(state: BridgePlaybackValueState) {
    applyValues(playbackValues(state))
}
