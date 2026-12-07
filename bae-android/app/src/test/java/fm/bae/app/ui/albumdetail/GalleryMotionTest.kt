package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveValue
import fm.bae.app.shots.GalleryScene
import fm.bae.app.shots.boardGallery
import fm.bae.app.shots.galleryStore
import fm.bae.app.ui.recompositionCount
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The gallery's motions, a swipe down and a tile's pulse, are read where the view lays out or draws, not in composition. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class GalleryMotionTest {
    @get:Rule
    val compose = createComposeRule()

    private val outside = mutableIntStateOf(0)

    private var dismissed = 0

    /** The gallery open; [clockStopped] holds the test clock before it opens, since a test that runs the clock itself is the one that lets infinite animations run. */
    private fun open(
        never: Set<String> = emptySet(),
        clockStopped: Boolean = false,
    ) {
        if (clockStopped) compose.mainClock.autoAdvance = false
        compose.setContent {
            // Read here, so that a change of it recomposes: the control that shows the count sees a recomposition.
            outside.intValue
            GalleryScene(
                store = galleryStore("Your files:front.jpg", never = never),
                read = LiveValue.Current(boardGallery("Your files:front.jpg,back.jpg")),
                onDismiss = { dismissed++ },
            )
        }
        settle(clockStopped)
        val before = recompositionCount()
        outside.intValue++
        // Written outside a composition: with the clock stopped and nothing on screen asking Compose for frames,
        // nothing else tells the runtime of the write.
        Snapshot.sendApplyNotifications()
        settle(clockStopped)
        assertTrue("the count sees a recomposition", recompositionCount() > before)
    }

    private fun settle(clockStopped: Boolean) {
        if (clockStopped) compose.mainClock.advanceTimeBy(100) else compose.waitForIdle()
    }

    @Test
    fun aSwipeDownFadesTheBackdropWithoutRecomposing() {
        open()
        val before = recompositionCount()

        compose.onRoot().performTouchInput { down(Offset(centerX, 200f)) }
        repeat(10) {
            compose.onRoot().performTouchInput { moveBy(Offset(0f, 20f)) }
            compose.waitForIdle()
        }
        assertEquals(before, recompositionCount())
        compose.onRoot().performTouchInput { up() }
        // The swipe went far enough to close the gallery, so every step of it reached the view.
        assertEquals(1, dismissed)
    }

    @Test
    fun aLoadingTilesPulseDrawsWithoutRecomposing() {
        open(never = setOf("Your files:back.jpg"), clockStopped = true)
        val before = recompositionCount()

        repeat(10) { compose.mainClock.advanceTimeBy(100) }
        assertEquals(before, recompositionCount())
    }
}
