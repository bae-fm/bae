package fm.bae.app.ui.albumdetail

import android.app.Application
import androidx.compose.runtime.Composable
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
import fm.bae.app.ui.work.WorkCounter
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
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

    private lateinit var counter: WorkCounter

    @Before
    fun startCounting() {
        counter = WorkCounter.start { compose.mainClock.currentTime }
    }

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    /** The runs of every composable of ours so far. */
    private fun compositions() = counter.compositions().values.sum()

    /** The gallery open; [clockStopped] holds the test clock before it opens, since a test that runs the clock itself is the one that lets infinite animations run. */
    private fun open(
        never: Set<String> = emptySet(),
        clockStopped: Boolean = false,
    ) {
        if (clockStopped) compose.mainClock.autoAdvance = false
        compose.setContent {
            // A change of it runs OutsideRead again: the control that shows the count sees a composition.
            OutsideRead(outside.intValue)
            GalleryScene(
                store = galleryStore("Your files:front.jpg", never = never),
                read = LiveValue.Current(boardGallery("Your files:front.jpg,back.jpg")),
                onDismiss = { dismissed++ },
            )
        }
        settle(clockStopped)
        val before = compositions()
        outside.intValue++
        // Written outside a composition: with the clock stopped and nothing on screen asking Compose for frames,
        // nothing else tells the runtime of the write.
        Snapshot.sendApplyNotifications()
        settle(clockStopped)
        assertTrue("the count sees a composition", compositions() > before)
    }

    private fun settle(clockStopped: Boolean) {
        if (clockStopped) compose.mainClock.advanceTimeBy(100) else compose.waitForIdle()
    }

    @Test
    fun aSwipeDownFadesTheBackdropWithoutRecomposing() {
        open()
        val before = compositions()

        compose.onRoot().performTouchInput { down(Offset(centerX, 200f)) }
        repeat(10) {
            compose.onRoot().performTouchInput { moveBy(Offset(0f, 20f)) }
            compose.waitForIdle()
        }
        assertEquals(before, compositions())
        compose.onRoot().performTouchInput { up() }
        // The swipe went far enough to close the gallery, so every step of it reached the view.
        assertEquals(1, dismissed)
    }

    @Test
    fun aLoadingTilesPulseDrawsWithoutRecomposing() {
        open(never = setOf("Your files:back.jpg"), clockStopped = true)
        val before = compositions()

        repeat(10) { compose.mainClock.advanceTimeBy(100) }
        assertEquals(before, compositions())
    }
}

/** Reads [value], so that a change of it runs this function again. */
@Suppress("UnusedParameter")
@Composable
private fun OutsideRead(value: Int) = Unit
