package fm.bae.app.shots

import androidx.compose.runtime.Composable
import fm.bae.app.creditLineNamed
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.TimelineLine
import fm.bae.app.playback.library
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.playback.AndroidSeekBar
import fm.bae.app.ui.playback.SeekBarState
import fm.bae.app.ui.playback.SeekBarWords
import fm.bae.app.ui.playback.SeekLineLook
import fm.bae.fastvalues.LatestStream
import uniffi.bae_bridge_playback.BridgeNowPlayingDisplay
import uniffi.bae_bridge_playback.BridgeTrackBuffered
import uniffi.bae_bridge_playback.BridgeTrackSpan
import uniffi.bae_bridge_shared.BridgeDurationClock
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

private const val TRACK_ID = "shot-track"
private const val DEFAULT_DURATION_SECONDS = 303L
private const val MILLIS_PER_SECOND = 1_000L

internal fun northboundTrack(
    title: String = "Low Tide Hours",
    cover: BridgeImageRef? = PreviewData.imageRef("Low Tide Hours"),
) = NowPlaying(
    trackId = TRACK_ID,
    display =
        BridgeNowPlayingDisplay.Library(
            BridgeListedTrack(
                trackId = TRACK_ID,
                display =
                    BridgeTrackDisplay(
                        title = title,
                        artistLine = creditLineNamed("Mara Quill"),
                        albumId = "alb-northbound",
                        releaseId = "rel-northbound",
                        albumTitle = "Northbound",
                        coverImage = cover,
                    ),
                durationClock = BridgeDurationClock(negative = false, hours = null, minutes = 0u, seconds = 0u),
                durationMs = 0uL,
                rating = BridgeTrackRating.Hidden,
            ),
        ),
    sidePausePrompt = null,
)

/** A playing track, its clock and its buffered audio spans. */
internal class PlayerStaging(
    elapsedSeconds: Long,
    held: List<BridgeTrackSpan>,
    val waitsOnStorage: Boolean = false,
    val track: NowPlaying = northboundTrack(),
    durationSeconds: Long = DEFAULT_DURATION_SECONDS,
) {
    private val durationMs = durationSeconds * MILLIS_PER_SECOND

    /** The track's line, which stands, so each shot draws the same place. */
    private val line =
        TimelineLine(
            trackId = track.trackId,
            positionMs = elapsedSeconds * MILLIS_PER_SECOND,
            durationMs = durationMs,
            moving = false,
            atMs = 0,
            seeks = 0,
        )
    val buffered = LatestStream.trackBuffered(mapOf(track.trackId to BridgeTrackBuffered(held))).source(track.trackId)
    val cover get() = track.display.library?.coverImage

    /** The seek row, with its clocks as the bar's words give them. */
    @Composable
    fun SeekRow(look: SeekLineLook = SeekLineLook.BAR) {
        AndroidSeekBar(
            line = line,
            buffered = buffered,
            words =
                SeekBarWords(
                    { shown, positionMs ->
                        SeekBarState(
                            progress = shown?.share(positionMs) ?: 0.0,
                            leading = clock(positionMs),
                            trailing = clock(durationMs),
                            seekable = true,
                        )
                    },
                    // A shot's line stands.
                    { _, _ -> null },
                ),
            onSeekRatio = {},
            onToggleRemaining = {},
            look = look,
        )
    }

    private fun clock(ms: Long): BridgeDurationClock = PreviewData.durationClock(ms.toULong())
}

/** The bar before anything plays: no position, no length, nothing buffered. */
internal val notPlaying = PlayerStaging(elapsedSeconds = 0, held = emptyList(), durationSeconds = 0)

/** A track a third of the way in, with its first 60% buffered. */
internal val playing =
    PlayerStaging(elapsedSeconds = 102, held = listOf(BridgeTrackSpan(0.0, 0.6)))

/** A track that has just started, with little buffered, waiting on storage for the rest. */
internal val waiting =
    PlayerStaging(
        elapsedSeconds = 5,
        held = listOf(BridgeTrackSpan(0.0, 0.04)),
        waitsOnStorage = true,
    )

/** [playing], while its load waits on storage, as the full player's preview draws it. */
internal val playingWaitingOnStorage =
    PlayerStaging(elapsedSeconds = 102, held = listOf(BridgeTrackSpan(0.0, 0.6)), waitsOnStorage = true)

/** A track whose first five seconds are here while its load waits on storage. */
internal val startingFromStorage =
    PlayerStaging(elapsedSeconds = 5, held = listOf(BridgeTrackSpan(0.0, 0.04)), waitsOnStorage = true)

/** [playing], for a track with no cover. */
internal val withoutCover =
    PlayerStaging(elapsedSeconds = 102, held = listOf(BridgeTrackSpan(0.0, 0.6)), track = northboundTrack(cover = null))

/** [playing], for a track whose title is long. */
internal val longTitled =
    PlayerStaging(
        elapsedSeconds = 102,
        held = listOf(BridgeTrackSpan(0.0, 0.6)),
        track = northboundTrack(title = "Low Tide Hours, the long version recorded live at the harbor"),
    )
