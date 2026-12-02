package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import fm.bae.app.creditLineText
import fm.bae.app.durationClockLabel
import fm.bae.app.durationUnitsText
import fm.bae.app.headingText
import fm.bae.app.text
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.TrackLead
import fm.bae.app.ui.components.TrackMark
import fm.bae.app.ui.components.TrackRowData
import uniffi.bae_bridge.BridgeRelease
import uniffi.bae_bridge.BridgeTrack
import uniffi.bae_bridge.BridgeTrackPlace

/** One item of the album's track list: a side's header, a track row or a side's play time. */
private sealed interface AlbumTrackItem {
    data class Side(
        val header: String,
    ) : AlbumTrackItem

    data class Track(
        val track: BridgeTrack,
        val place: BridgeTrackPlace,
    ) : AlbumTrackItem

    data class SideTime(
        val label: String,
    ) : AlbumTrackItem
}

/**
 * The items of a release's tracks by side: each side's header, its rows touching, and its play time when there are
 * several sides. [albumTrackGroups] draws them and [indexOf] finds a track's, so the two agree on the list.
 */
internal class AlbumTrackList private constructor(
    private val items: List<AlbumTrackItem>,
) {
    /** The index among the list's items of the track at [place]. */
    fun indexOf(place: BridgeTrackPlace): Int {
        val index = items.indexOfFirst { it is AlbumTrackItem.Track && it.place == place }
        check(index >= 0) { "the release has no track at $place" }
        return index
    }

    internal fun LazyListScope.draw(
        positionColumnWidth: Dp,
        playback: AlbumPlaybackState,
        callbacks: AlbumDetailCallbacks,
        context: android.content.Context,
    ) {
        itemsIndexed(items, key = { index, item -> item.key(index) }) { _, item ->
            when (item) {
                is AlbumTrackItem.Side -> {
                    AndroidEyebrow(text = item.header)
                }

                is AlbumTrackItem.Track -> {
                    AlbumTrackRow(item.track, positionColumnWidth, playback, callbacks, context)
                }

                is AlbumTrackItem.SideTime -> {
                    Text(
                        text = item.label,
                        style = ThemeText.detail.style,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = ThemeSpace.related),
                    )
                }
            }
        }
    }

    companion object {
        fun of(
            release: BridgeRelease,
            context: android.content.Context,
        ): AlbumTrackList =
            AlbumTrackList(
                buildList {
                    release.trackGroups.forEachIndexed { groupIndex, group ->
                        val header = group.side.headingText(context)
                        if (header.isNotEmpty()) add(AlbumTrackItem.Side(header))
                        group.tracks.forEachIndexed { trackIndex, track ->
                            val place = BridgeTrackPlace(groupIndex.toUInt(), trackIndex.toUInt())
                            add(AlbumTrackItem.Track(track, place))
                        }
                        // The header shows the total, so the list shows a side's play time
                        // only when core sets showsTime on its group.
                        val groupDurationLabel = context.durationUnitsText(group.totalDuration)
                        if (group.showsTime && groupDurationLabel.isNotEmpty()) {
                            add(AlbumTrackItem.SideTime(groupDurationLabel))
                        }
                    }
                },
            )
    }
}

/** The key of the item at [index]: a track's id, so its row keeps its place, and the index for the rest. */
private fun AlbumTrackItem.key(index: Int): String =
    when (this) {
        is AlbumTrackItem.Track -> track.id
        else -> "item:$index"
    }

/** The release's tracks by side, drawn from [list]. */
internal fun LazyListScope.albumTrackGroups(
    list: AlbumTrackList,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) = with(list) { draw(positionColumnWidth, playback, callbacks, context) }

@Composable
private fun AlbumTrackRow(
    track: BridgeTrack,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    val isCurrent = track.id == playback.currentTrackId
    AndroidTrackRow(
        data =
            TrackRowData(
                title = track.title,
                line = track.displayArtist?.let(context::creditLineText),
                duration = context.durationClockLabel(track.durationClock),
                lead = TrackLead.Position(track.positionText, positionColumnWidth),
                mark =
                    if (!isCurrent) {
                        TrackMark.NONE
                    } else if (playback.isPlaying) {
                        TrackMark.PLAYING
                    } else {
                        TrackMark.CURRENT
                    },
            ),
        menu =
            callbacks.track.menu(
                trackId = track.id,
                title = track.title,
                onPlay = { callbacks.onPlayTrack(track.id) },
            ),
        onClick = {
            if (isCurrent) {
                callbacks.onTogglePlayPause()
            } else {
                callbacks.onPlayTrack(track.id)
            }
        },
    )
}
