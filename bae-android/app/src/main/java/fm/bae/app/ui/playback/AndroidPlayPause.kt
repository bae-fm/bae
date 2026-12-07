package fm.bae.app.ui.playback

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidIconButton

/** How far the arc sits outside the glyph, on each side. */
private val arcClearance = 8.dp

/**
 * Play/pause toggle, its glyph [iconSize], which differs between the bar and
 * the expanded player. While core loads a track it shows pause, and a press
 * makes the track start paused when it finishes loading. While
 * [waitsOnStorage] is true, an arc turns around it.
 */
@Composable
fun AndroidPlayPause(
    isPlaying: Boolean,
    iconSize: Dp,
    waitsOnStorage: Boolean,
    onToggle: () -> Unit,
) {
    val accent = MaterialTheme.colorScheme.primary.toArgb()
    val waiting = stringResource(R.string.downloading_the_track)
    val box = iconSize + arcClearance * 2
    Box(contentAlignment = Alignment.Center) {
        // Under the button, so the button takes every press.
        if (waitsOnStorage) {
            val arc =
                checkNotNull(StorageWaitArcSize.entries.firstOrNull { it.box == box }) { "no storage wait arc is $box" }
            AndroidView(
                modifier = Modifier.size(arc.box),
                factory = { context -> StorageWaitArcView(context, arc) },
                update = { arc -> arc.style(color = accent, label = waiting) },
            )
        }
        // Room around the glyph, so the arc turns clear of it at either size.
        AndroidIconButton(
            icon = if (isPlaying) SymbolIcons.Pause else SymbolIcons.PlayArrow,
            contentDescription = stringResource(if (isPlaying) R.string.pause else R.string.play),
            onClick = onToggle,
            modifier = Modifier.size(box),
            glyph = iconSize,
        )
    }
}
