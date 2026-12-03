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
import uniffi.bae_bridge.BridgeTrack
import uniffi.bae_bridge.BridgeTrackListItem

/** The key of the item at [index]: a track's id, so its row keeps its place, and the index for the rest. */
private fun BridgeTrackListItem.key(index: Int): String =
    when (this) {
        is BridgeTrackListItem.Track -> track.id
        else -> "item:$index"
    }

/** The release's track list as core gives its [items]: each side's heading, its rows and its play time. */
internal fun LazyListScope.albumTrackGroups(
    items: List<BridgeTrackListItem>,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    itemsIndexed(items, key = { index, item -> item.key(index) }) { _, item ->
        // The album page's column: the list pads no sides, so the details below the tracks can span the screen.
        Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge)) {
            TrackListItem(item, positionColumnWidth, playback, callbacks, context)
        }
    }
}

@Composable
private fun TrackListItem(
    item: BridgeTrackListItem,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    when (item) {
        is BridgeTrackListItem.Side -> {
            AndroidEyebrow(text = item.side.headingText(context))
        }

        is BridgeTrackListItem.Track -> {
            AlbumTrackRow(item.track, positionColumnWidth, playback, callbacks, context)
        }

        is BridgeTrackListItem.SideTime -> {
            Text(
                text = context.durationUnitsText(item.time),
                style = ThemeText.detail.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(top = ThemeSpace.related),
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
    )
}
