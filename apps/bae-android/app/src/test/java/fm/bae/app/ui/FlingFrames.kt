package fm.bae.app.ui

import androidx.compose.foundation.gestures.ScrollableState
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import org.junit.Assert.assertTrue

/** Frames into a fling, which goes on for longer. */
private const val FRAMES_BEFORE_THE_ARRIVAL = 6

/**
 * Flings the list or grid of [state] up and runs [arrival] a few frames into the fling. Gives what [shown] reads after
 * each frame from there to the fling's end, the first of them the frame that draws the arrival. The test holds the
 * clock.
 */
internal fun <T> ComposeTestRule.framesOfAFling(
    state: ScrollableState,
    arrival: () -> Unit,
    shown: () -> T,
): List<T> {
    onNode(hasScrollToIndexAction()).performTouchInput { swipeUp() }
    repeat(FRAMES_BEFORE_THE_ARRIVAL) { mainClock.advanceTimeByFrame() }
    assertTrue("the fling ended before the arrival", state.isScrollInProgress)
    runOnUiThread(arrival)
    return buildList {
        do {
            mainClock.advanceTimeByFrame()
            add(runOnUiThread(shown))
        } while (state.isScrollInProgress)
    }
}
