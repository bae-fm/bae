package fm.bae.app.ui.playback

import androidx.annotation.DrawableRes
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
import fm.bae.app.LocalBugReports
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.work.countsLayout

/** How far the arc sits outside the glyph, on each side. */
private val arcClearance = 8.dp

/**
 * The play/pause control's two sizes: its glyph in the bar and in the full player, and the drawing of the arc around
 * it, whose viewport is the control's box in dp so that the arc's stroke is 2.5dp at both.
 */
internal enum class PlayPauseSize(
    val glyph: Dp,
    @param:DrawableRes val arc: Int,
) {
    BAR(ThemeIcon.large, R.drawable.storage_wait_arc_bar),
    FULL(ThemeIcon.androidTransportPlay, R.drawable.storage_wait_arc_full),
    ;

    /** The control's box: the glyph with room around it, so the arc turns clear of it. */
    val box: Dp get() = glyph + arcClearance * 2
}

/**
 * Play/pause toggle at [size], which differs between the bar and the
 * expanded player. While core loads a track it shows pause, and a press
 * makes the track start paused when it finishes loading. While
 * [waitsOnStorage] is true, an arc turns around it.
 */
@Composable
internal fun AndroidPlayPause(
    isPlaying: Boolean,
    size: PlayPauseSize,
    waitsOnStorage: Boolean,
    onToggle: () -> Unit,
) {
    val accent = MaterialTheme.colorScheme.primary.toArgb()
    val waiting = stringResource(R.string.downloading_the_track)
    Box(contentAlignment = Alignment.Center, modifier = Modifier.countsLayout("AndroidPlayPause")) {
        // Under the button, so the button takes every press.
        if (waitsOnStorage) {
            val bugs = LocalBugReports.current
            AndroidView(
                modifier = Modifier.size(size.box),
                factory = { context -> StorageWaitArcView(context, size.arc, bugs) },
                update = { arc -> arc.style(color = accent, label = waiting) },
            )
        }
        // Room around the glyph, so the arc turns clear of it at either size.
        AndroidIconButton(
            icon = if (isPlaying) SymbolIcons.Pause else SymbolIcons.PlayArrow,
            contentDescription = stringResource(if (isPlaying) R.string.pause else R.string.play),
            onClick = onToggle,
            modifier = Modifier.size(size.box),
            glyph = size.glyph,
        )
    }
}
