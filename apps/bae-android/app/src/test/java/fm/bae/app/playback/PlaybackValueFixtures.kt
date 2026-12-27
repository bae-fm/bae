package fm.bae.app.playback

import fm.bae.app.creditLineNamed
import uniffi.bae_bridge_playback.BridgeLoadingTrack
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeNowPlayingTrack
import uniffi.bae_bridge_playback.BridgePlaybackContext
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_playback.BridgePlaybackPauseReason
import uniffi.bae_bridge_playback.BridgePlaybackTimeline
import uniffi.bae_bridge_playback.BridgePlaybackValueState
import uniffi.bae_bridge_playback.BridgePlaybackValues
import uniffi.bae_bridge_playback.BridgePlayingTrack
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playback.BridgeQueueStatus
import uniffi.bae_bridge_playback.BridgeRepeatMode
import uniffi.bae_bridge_playback.BridgeTimelinePoint
import uniffi.bae_bridge_playback.BridgeUpNext
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

internal fun playbackValues(
    state: BridgePlaybackValueState,
    volume: Float = 1f,
    isMuted: Boolean = false,
    failure: BridgePlaybackErrorReason? = null,
): BridgePlaybackValues =
    BridgePlaybackValues(
        state = state,
        volume = volume,
        isMuted = isMuted,
        remote = uniffi.bae_bridge_playback.BridgeRemotePlayback.Local,
        failure = failure,
    )

/** The queue's status as its read delivers it. */
internal fun queueStatus(
    context: BridgePlaybackContext? = null,
    shuffled: Boolean = false,
    repeatMode: BridgeRepeatMode = BridgeRepeatMode.OFF,
    hasNext: Boolean = false,
    hasPrevious: Boolean = false,
    isEmpty: Boolean = true,
): BridgeQueueStatus =
    BridgeQueueStatus(
        context = context,
        shuffled = shuffled,
        repeatMode = repeatMode,
        hasNext = hasNext,
        hasPrevious = hasPrevious,
        isEmpty = isEmpty,
    )

/** Up Next's answer as its read delivers it: [entries] and their count. */
internal fun upNextAnswer(entries: List<BridgeQueueEntry>): BridgeUpNext = BridgeUpNext(count = entries.size.toUInt(), entries = entries)

/** One queue as a test sets it up: what the Up Next read and the status read each deliver. */
internal class QueueSnapshot(
    val manual: List<BridgeQueueEntry>,
    val status: BridgeQueueStatus,
)

internal fun queueSnapshot(
    manual: List<BridgeQueueEntry>,
    context: BridgePlaybackContext?,
    shuffled: Boolean,
    hasNext: Boolean,
    hasPrevious: Boolean,
    isEmpty: Boolean,
): QueueSnapshot =
    QueueSnapshot(
        manual,
        queueStatus(
            context = context,
            shuffled = shuffled,
            hasNext = hasNext,
            hasPrevious = hasPrevious,
            isEmpty = isEmpty,
        ),
    )

/** Tell the player [value]'s Up Next and then its status, as the two reads do. */
internal fun BaeCorePlayer.onQueueValue(value: QueueSnapshot) {
    onUpNext(upNextAnswer(value.manual))
    onQueueStatus(value.status)
}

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
        durationMs = 0uL,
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
