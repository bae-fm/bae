package fm.bae.app.ui.components

import androidx.compose.foundation.combinedClickable
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.ThemeSpace

/**
 * What a track row does when the person holds it: a tap runs [onClick], a long press opens the [menu] through [open],
 * the screen reader lists the menu's actions on the row, and the row draws the pressed layer while the menu is open.
 * A row with a [drag] handle closes the menu once the finger moves, which moves the row.
 */
@Composable
internal fun Modifier.heldForMenu(
    menu: TrackMenuActions?,
    onClick: (() -> Unit)?,
    title: String,
    inset: Dp,
    open: Boolean,
    onOpenChange: (Boolean) -> Unit,
    drag: Modifier?,
): Modifier =
    this
        .then(if (drag != null) Modifier.closesMenuOnMove(open) { onOpenChange(false) } else Modifier)
        .then(if (open) Modifier.pressedLayer(inset) else Modifier)
        .then(menu?.let { Modifier.menuActionsForScreenReaders(it) } ?: Modifier)
        .then(opensMenuOnLongPress(onClick, menu?.let { { onOpenChange(true) } }, title))
        // After the long press's handler, so the handle takes each move first: the handler consumes the events that
        // follow its long press, and a drag ends at a consumed event.
        .then(drag ?: Modifier)

/** A tap runs [onClick] and a long press runs [onLongPress], each only when the row has it. */
@Composable
private fun opensMenuOnLongPress(
    onClick: (() -> Unit)?,
    onLongPress: (() -> Unit)?,
    title: String,
): Modifier =
    if (onClick == null && onLongPress == null) {
        Modifier
    } else {
        Modifier.combinedClickable(
            onClick = onClick ?: {},
            onLongClick = onLongPress,
            onLongClickLabel = stringResource(R.string.track_options, title),
        )
    }

/**
 * The row under the finger as it moves: while the menu is [open], once the finger moves past the slop the menu a long
 * press opened closes. The handler restarts when [open] changes, so it always reads the current value.
 */
private fun Modifier.closesMenuOnMove(
    open: Boolean,
    close: () -> Unit,
): Modifier =
    composed {
        val closeNow = rememberUpdatedState(close)
        pointerInput(open) {
            if (!open) return@pointerInput
            awaitPointerEventScope {
                // The finger's moves added up, not its place in the row: a dragged row moves with the finger.
                var moved = Offset.Zero
                while (true) {
                    val held = awaitPointerEvent(PointerEventPass.Initial).changes.firstOrNull { it.pressed }
                    if (held == null) {
                        moved = Offset.Zero
                    } else {
                        moved += held.positionChange()
                        if (moved.getDistance() > viewConfiguration.touchSlop) {
                            closeNow.value()
                            moved = Offset.Zero
                        }
                    }
                }
            }
        }
    }

/**
 * The pressed state layer: the accent tint behind the row, 8dp past its contents ([inset] is how far they are in from
 * the row's edges), drawn on its own so the contents stay where they are.
 */
@Composable
private fun Modifier.pressedLayer(inset: Dp): Modifier {
    val color = MaterialTheme.colorScheme.primary.copy(alpha = ThemeOpacity.tint)
    val shape = MaterialTheme.shapes.small
    val density = LocalDensity.current
    val reach = with(density) { (ThemeSpace.related - inset).toPx() }
    return drawBehind {
        val layer = Size(size.width + 2 * reach, size.height)
        val outline = shape.createOutline(layer, layoutDirection, this)
        translate(left = -reach) { drawOutline(outline, color) }
    }
}
