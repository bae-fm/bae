package fm.bae.app.ui.playback

import android.view.ViewGroup
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import fm.bae.app.R
import fm.bae.app.data.receiverWithoutVolume
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

/**
 * The volume slider: the full player's seek line, drawn the same way, at [value] (0 to 1), a gap of
 * [ThemeSpace.related] to each side. It reports the level under the finger as it moves,
 * [onValueChange], and the level the drag ended on, [onValueChangeFinished]. A drag that the system takes
 * over, or that the slider leaves the screen under, ends on no level, [onValueChangeCancelled].
 */
@Composable
fun AndroidVolumeSlider(
    value: Float,
    onValueChange: (Float) -> Unit,
    onValueChangeFinished: () -> Unit,
    onValueChangeCancelled: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val label = stringResource(R.string.volume)
    val valueNow by rememberUpdatedState(value)
    val onValueChangeNow by rememberUpdatedState(onValueChange)
    val onValueChangeFinishedNow by rememberUpdatedState(onValueChangeFinished)
    val onValueChangeCancelledNow by rememberUpdatedState(onValueChangeCancelled)
    // The view pads its line by the thumb's half, so the line itself, which the design draws a gap from
    // each side, starts that far inside the view: the view reaches past the gap by the same amount.
    val thumbHalf = with(LocalDensity.current) { SeekLineLook.LARGE.thumbHalfPx(density).toDp() }
    AndroidView(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.related - thumbHalf)
                .countsLayout("AndroidVolumeSlider"),
        factory = { context ->
            val density = context.resources.displayMetrics.density
            SeekLineView(context, SeekLineLook.LARGE).apply {
                layoutParams =
                    ViewGroup.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        (look.touchHeightDp * density).roundToInt(),
                    )
                onTrackedTo = { onValueChangeNow(fraction.toFloat()) }
                onTrackingStopped = { onValueChangeFinishedNow() }
                onTrackingCancelled = {
                    // A touch that ends within one frame never changed [value], so no update puts the line back.
                    fraction = valueNow.toDouble()
                    onValueChangeCancelledNow()
                }
            }
        },
        onRelease = { line -> line.cancelTouch() },
        update = { line ->
            line.contentDescription = label
            line.accent = colors.primary.toArgb()
            line.trackColor = colors.primary.copy(alpha = ThemeOpacity.tintStrong).toArgb()
            line.fraction = value.toDouble()
        },
    )
}

/**
 * The full player's volume row: mute and the [AndroidVolumeSlider], or, casting to a receiver that
 * takes no volume from bae, the line saying where its volume is set.
 */
@Composable
fun AndroidVolumeRow(
    volume: Float,
    isMuted: Boolean,
    onSetMuted: (Boolean) -> Unit,
    onDragVolume: (Float) -> Unit,
    onCancelDrag: () -> Unit,
    onSetVolume: suspend (Float) -> Unit,
    receiverWithoutVolume: String? = null,
) {
    // A receiver that takes no volume from bae keeps its volume itself: no mute
    // and no slider, which could only be refused, and a line saying where it is set.
    if (receiverWithoutVolume != null) {
        Box(
            modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp).countsLayout("AndroidVolumeRow"),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = stringResource(R.string.volume_set_on_receiver, receiverWithoutVolume),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
            )
        }
        return
    }
    // Follow the finger from a local value while dragging, moving the output
    // as it goes. When the drag ends, the row calls onSetVolume once with the
    // last level and shows that level until the call returns; then the slider
    // shows [volume]. A cancelled drag shows [volume] at once.
    var dragVolume by remember { mutableStateOf<Float?>(null) }
    val scope = rememberCoroutineScope()
    // Mute and the slider follow the level, not the text.
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        Row(
            modifier = Modifier.fillMaxWidth().countsLayout("AndroidVolumeRow"),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AndroidIconButton(
                icon = if (isMuted) SymbolIcons.VolumeOff else SymbolIcons.VolumeUp,
                contentDescription = stringResource(if (isMuted) R.string.unmute else R.string.mute),
                onClick = { onSetMuted(!isMuted) },
                tone = IconTone.MUTED,
            )
            AndroidVolumeSlider(
                value = dragVolume ?: volume,
                onValueChange = {
                    dragVolume = it
                    onDragVolume(it)
                },
                onValueChangeFinished = {
                    dragVolume?.let { level ->
                        scope.launch {
                            onSetVolume(level)
                            // When a new drag started while onSetVolume ran, keep that drag's level.
                            if (dragVolume == level) dragVolume = null
                        }
                    }
                },
                onValueChangeCancelled = {
                    dragVolume = null
                    onCancelDrag()
                },
                modifier = Modifier.weight(1f),
            )
        }
    }
}
