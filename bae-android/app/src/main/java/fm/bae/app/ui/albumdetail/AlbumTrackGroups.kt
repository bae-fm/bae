package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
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

/**
 * The release's tracks by side: each side's header, its rows touching, and its play time when there are
 * several sides.
 */
internal fun LazyListScope.albumTrackGroups(
    release: BridgeRelease,
    positionColumnWidth: Dp,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    context: android.content.Context,
) {
    release.trackGroups.forEach { group ->
        val header = group.side.headingText(context)
        if (header.isNotEmpty()) {
            item {
                AndroidEyebrow(text = header)
            }
        }
        items(group.tracks, key = { it.id }) { track ->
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
        // The header shows the total, so the list shows a side's play time
        // only when core sets showsTime on its group.
        val groupDurationLabel = context.durationUnitsText(group.totalDuration)
        if (group.showsTime && groupDurationLabel.isNotEmpty()) {
            item {
                Text(
                    text = groupDurationLabel,
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = ThemeSpace.related),
                )
            }
        }
    }
}
