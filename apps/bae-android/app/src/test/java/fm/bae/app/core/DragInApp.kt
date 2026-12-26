package fm.bae.app.core

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.performTouchInput

/** Longer than the press that lifts a row of a list to drag it. */
private const val LONG_PRESS_AND_MORE_MS = 1_000L

/** How many moves of the finger a drag takes, so the row passes each row on the way. */
private const val DRAG_STEPS = 12

/** Presses the middle of [row] long enough to lift it, and keeps the finger down. */
internal fun InAppRule.lift(row: SemanticsNodeInteraction) {
    row.performTouchInput { down(center) }
    mainClock.advanceTimeBy(LONG_PRESS_AND_MORE_MS)
    waitForIdle()
}

/** Moves the finger that is down [distance] pixels down the screen, over [on], a node that stays during the drag. */
internal fun InAppRule.drag(
    on: SemanticsNodeInteraction,
    distance: Float,
) {
    repeat(DRAG_STEPS) {
        on.performTouchInput { moveBy(Offset(0f, distance / DRAG_STEPS)) }
        waitForIdle()
    }
}

/** Lifts the finger, over [on]. */
internal fun InAppRule.release(on: SemanticsNodeInteraction) {
    on.performTouchInput { up() }
    waitForIdle()
}
