package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Snackbar
import androidx.compose.material3.SnackbarData
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.ui.work.countsOnSizeChanged

/**
 * How much of the screen's bottom the now-playing bars take, for the snackbar to float above. Each bar that is
 * showing reports its height under its own key and takes it back when it leaves.
 */
class SnackbarLift {
    private val heights = mutableStateMapOf<Any, Int>()

    /** The tallest bar showing, in pixels; 0 when none is. */
    val height: Int get() = heights.values.maxOrNull() ?: 0

    internal fun report(
        key: Any,
        pixels: Int,
    ) {
        heights[key] = pixels
    }

    internal fun withdraw(key: Any) {
        heights.remove(key)
    }
}

/** The lift the app's snackbar host reads, if there is one. */
val LocalSnackbarLift = compositionLocalOf<SnackbarLift?> { null }

/** Marks this a bar the snackbar floats above: its measured height is the lift while it is composed. */
@Composable
fun Modifier.liftsSnackbar(): Modifier {
    val lift = LocalSnackbarLift.current ?: return this
    val key = remember { Any() }
    DisposableEffect(lift, key) { onDispose { lift.withdraw(key) } }
    return countsOnSizeChanged("liftsSnackbar") { lift.report(key, it.height) }
}

/** Material's SnackbarData overload pads the snackbar 12dp on each side, and the board keeps it, outside its alert. */
private val SNACKBAR_MARGIN = 12.dp

/**
 * The box the board gives the close glyph, and the glyph in it. Material's one-row layout pads the end of a
 * snackbar that has a dismiss action by nothing, expecting a 48dp icon button, so the close takes the board's
 * 8dp on each side itself.
 */
private val CLOSE_BOX = 32.dp

/** The snackbar host over the whole screen, at its bottom. */
@Composable
fun AndroidSnackbarOverlay(
    state: SnackbarHostState,
    lift: SnackbarLift,
) {
    Box(modifier = Modifier.fillMaxSize().countsLayout("AndroidSnackbarOverlay")) {
        AndroidSnackbarHost(state = state, lift = lift, modifier = Modifier.align(Alignment.BottomCenter))
    }
}

/** The app's one snackbar host: [state]'s messages, floated above the now-playing bar when one is showing. */
@Composable
fun AndroidSnackbarHost(
    state: SnackbarHostState,
    lift: SnackbarLift,
    modifier: Modifier = Modifier,
) {
    val above = with(LocalDensity.current) { lift.height.toDp() }
    SnackbarHost(
        hostState = state,
        modifier = modifier.padding(SNACKBAR_MARGIN).padding(bottom = above).countsLayout("AndroidSnackbarHost"),
    ) { data -> AndroidSnackbar(data) }
}

/** A message in the inverse colours, with its action and its close, which is a 20 dp glyph in a 32 dp box. */
@Composable
private fun AndroidSnackbar(data: SnackbarData) {
    val visuals = data.visuals
    Snackbar(
        action =
            visuals.actionLabel?.let { label ->
                {
                    AndroidButton(
                        onClick = data::performAction,
                        kind = ButtonKind.TEXT,
                        tone = ButtonTone.INVERSE,
                    ) { Text(label) }
                }
            },
        dismissAction =
            if (visuals.withDismissAction) {
                {
                    AndroidIconButton(
                        icon = SymbolIcons.Close,
                        contentDescription = stringResource(R.string.close),
                        onClick = data::dismiss,
                        modifier = Modifier.padding(horizontal = ThemeSpace.related).size(CLOSE_BOX),
                        glyph = ThemeIcon.medium,
                    )
                }
            } else {
                null
            },
        modifier = Modifier.countsLayout("AndroidSnackbar"),
    ) {
        Text(visuals.message)
    }
}
