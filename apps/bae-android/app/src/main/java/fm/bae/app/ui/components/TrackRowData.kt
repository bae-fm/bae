package fm.bae.app.ui.components

import android.content.Context
import androidx.compose.ui.unit.Dp
import fm.bae.app.creditLineText
import fm.bae.app.durationClockLabel
import fm.bae.app.namesLine
import uniffi.bae_bridge_shared.BridgeCurrentTrackState
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay

/** What leads a track row: the track's number on the album page, or when the play began in History. */
sealed interface TrackLead {
    /** The track's number, in a column [width] wide that every row of the release shares. */
    data class Position(
        val label: String,
        val width: Dp,
    ) : TrackLead

    /** The time of day a History play began. */
    data class Time(
        val label: String,
    ) : TrackLead
}

/**
 * What a row of a list that draws covers adds: the release's [cover], or the plain tile while the release has none,
 * and, in History, [who] played the track, whose picture ends the row.
 */
data class TrackListing(
    val cover: BridgeImageRef?,
    val who: AvatarFace? = null,
)

/**
 * Whether a track row is the playing track's: [NONE] is any other track, [CURRENT] the track while it is paused and
 * [PLAYING] while it plays or loads. A current track's title is accent, and on a row with a position the number gives
 * way to the play mark while paused and the speaker while it plays.
 */
enum class TrackMark {
    NONE,
    CURRENT,
    PLAYING,
}

/**
 * How a row draws [current], what playback does with the row's track, which the row's read gives. A track that loads
 * draws as playing, as the transport does through a track change.
 */
fun trackMark(current: BridgeCurrentTrackState?): TrackMark =
    when (current) {
        null -> TrackMark.NONE
        BridgeCurrentTrackState.PAUSED -> TrackMark.CURRENT
        BridgeCurrentTrackState.LOADING, BridgeCurrentTrackState.PLAYING -> TrackMark.PLAYING
    }

/**
 * What a track row shows. The album page's row has a position [lead] and no [listing], since the page's header shows
 * the cover; every other list's row has a [listing], and History's a time lead. [line] is the credit line and the
 * album joined by a comma, or null for no line, and [duration] is null while the length is not known.
 */
data class TrackRowData(
    val title: String,
    val line: String?,
    val duration: String?,
    val lead: TrackLead? = null,
    val mark: TrackMark = TrackMark.NONE,
    val listing: TrackListing? = null,
)

/** The line under a track's title in every list but the album page: its credit line and its album joined by a comma. */
fun Context.trackLine(display: BridgeTrackDisplay): String? =
    namesLine(listOf(display.artistLine?.let { creditLineText(it) }, display.albumTitle)).takeIf { it.isNotEmpty() }

/**
 * What a list shows of [track], which every list but the album page gives as every list does: its release cover, its
 * title, its credit line and its album joined by a comma, and its length. [current] marks the playing track, [lead]
 * and [who] are the lead and the listener of the lists that have them.
 */
fun Context.listedTrackRow(
    track: BridgeListedTrack,
    current: BridgeCurrentTrackState?,
    lead: TrackLead? = null,
    who: AvatarFace? = null,
) = TrackRowData(
    title = track.display.title,
    line = trackLine(track.display),
    duration = durationClockLabel(track.durationClock),
    lead = lead,
    mark = trackMark(current),
    listing = TrackListing(track.display.coverImage, who),
)
