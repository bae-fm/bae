package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.height
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.work.WorkCounter
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidLibraryHeaderTest {
    @get:Rule
    val compose = createComposeRule()

    private lateinit var counter: WorkCounter

    @Before
    fun startCounting() {
        counter = WorkCounter.start { compose.mainClock.currentTime }
    }

    @After
    fun stopCounting() {
        WorkCounter.stop()
    }

    @Test
    fun theCollapseMovesTheHeadingWithoutRecomposingTheHeader() {
        val collapse = mutableFloatStateOf(0f)
        // The clock moves only by the frames this test advances, so the layout it reads is the same on every run.
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme {
                AndroidLibraryHeader(
                    state = LibraryBrowserState(),
                    collapse = { collapse.floatValue },
                    onShuffleLibrary = {},
                    onLibraries = {},
                    syncActivity = {},
                    person = {},
                )
            }
        }
        compose.mainClock.advanceTimeBy(16)
        val fullHeight = compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height
        val composedAtTop = counter.compositions()

        for (step in 1..10) {
            collapse.floatValue = step / 10f
            // With the clock held, the first wait hands the write to Compose, the frames compose and lay it out, and
            // the second wait lets the window finish them before the count is read.
            compose.waitForIdle()
            compose.mainClock.advanceTimeBy(32)
            compose.waitForIdle()
        }

        assertEquals(composedAtTop, counter.compositions())
        assertTrue(compose.onNodeWithText("Albums").getUnclippedBoundsInRoot().height < fullHeight)
    }

    @Test
    fun theHeadingFollowsTheScrollThroughTheFirstStretch() {
        assertEquals(0f, headingCollapse(firstIndex = 0, firstOffset = 0, distance = 100f, scrolling = true))
        assertEquals(0.3f, headingCollapse(firstIndex = 0, firstOffset = 30, distance = 100f, scrolling = true))
        assertEquals(1f, headingCollapse(firstIndex = 0, firstOffset = 140, distance = 100f, scrolling = true))
        assertEquals(1f, headingCollapse(firstIndex = 3, firstOffset = 0, distance = 100f, scrolling = true))
    }

    @Test
    fun aScrollThatStopsPartWayLeavesTheHeadingAtTheNearerSize() {
        assertEquals(0f, headingCollapse(firstIndex = 0, firstOffset = 30, distance = 100f, scrolling = false))
        assertEquals(1f, headingCollapse(firstIndex = 0, firstOffset = 70, distance = 100f, scrolling = false))
    }
}
