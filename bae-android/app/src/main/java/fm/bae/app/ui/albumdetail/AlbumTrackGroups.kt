package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Box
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
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeDurationUnits
import uniffi.bae_bridge.BridgeRevealedTrack
import uniffi.bae_bridge.BridgeTrack
import uniffi.bae_bridge.BridgeTrackGroup
import uniffi.bae_bridge.BridgeTrackSide

/** One item of the one-column track list: a side's heading, a track, or a side's play time. */
internal sealed interface TrackListItem {
    data class Side(
        val side: BridgeTrackSide,
    ) : TrackListItem

    data class Track(
        val track: BridgeTrack,
    ) : TrackListItem

    data class SideTime(
        val time: BridgeDurationUnits,
    ) : TrackListItem
}

/** Whether the list shows [group]'s side as a heading before its tracks: a flat group has none. */
private fun hasHeading(group: BridgeTrackGroup): Boolean = group.side !is BridgeTrackSide.Flat

/**
 * The items of the track list of [groups], each side's heading when it has one, then its tracks, then its play time
 * when its group shows one.
 */
internal fun trackListItems(groups: List<BridgeTrackGroup>): List<TrackListItem> =
    groups.flatMap { group ->
        buildList {
            if (hasHeading(group)) add(TrackListItem.Side(group.side))
            group.tracks.forEach { add(TrackListItem.Track(it)) }
            group.totalDuration?.takeIf { group.showsTime }?.let { add(TrackListItem.SideTime(it)) }
        }
    }

/** The place among [trackListItems] of the track that [revealed] names in [groups]. */
internal fun revealedItemIndex(
    groups: List<BridgeTrackGroup>,
    revealed: BridgeRevealedTrack,
): Int {
    val group = revealed.groupIndex.toInt()
    val heading = if (hasHeading(groups[group])) 1 else 0
    return trackListItems(groups.take(group)).size + heading + revealed.trackIndex.toInt()
}

/** The key of the item at [index]: a track's id, so its row keeps its place, and the index for the rest. */
private fun TrackListItem.key(index: Int): String =
    when (this) {
        is TrackListItem.Track -> track.id
        else -> "item:$index"
    }

/** The release's track list as its [items]: each side's heading, its rows and its play time. */
internal fun LazyListScope.albumTrackGroups(
    items: List<TrackListItem>,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    itemsIndexed(items, key = { index, item -> item.key(index) }) { _, item ->
        // The album page's column: the list pads no sides, so the details below the tracks can span the screen.
        Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge)) {
            TrackListItemRow(item, positionColumnWidth, playback, callbacks, context)
        }
    }
}

@Composable
private fun TrackListItemRow(
    item: TrackListItem,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    when (item) {
        is TrackListItem.Side -> {
            AndroidEyebrow(text = item.side.headingText(context), modifier = Modifier.countsLayout("TrackListItemRow"))
        }

        is TrackListItem.Track -> {
            AlbumTrackRow(
                item.track,
                positionColumnWidth,
                playback,
                callbacks,
                context,
                modifier = Modifier.countsLayout("TrackListItemRow"),
            )
        }

        is TrackListItem.SideTime -> {
            Text(
                text = context.durationUnitsText(item.time),
                style = ThemeText.detail.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(top = ThemeSpace.related).countsLayout("TrackListItemRow"),
            )
        }
    }
}

@Composable
private fun AlbumTrackRow(
    track: BridgeTrack,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
    modifier: Modifier = Modifier,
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
                if (playback.isPlaying) callbacks.onPause() else callbacks.onResume()
            } else {
                callbacks.onPlayTrack(track.id)
            }
        },
        modifier = modifier.countsLayout("AlbumTrackRow"),
    )
}
