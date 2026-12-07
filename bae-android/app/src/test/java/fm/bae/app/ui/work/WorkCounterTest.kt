package fm.bae.app.ui.work

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidEyebrow
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** A test reads the work a counted composable did: its composition runs and its root node's layout questions. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class WorkCounterTest {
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
    fun aCountedComposableReportsItsCompositionsAndLayout() {
        var label by mutableStateOf("Side A")
        compose.setContent {
            TestTheme {
                // The column asks the eyebrow its widest intrinsic width before it measures it.
                Column(Modifier.width(IntrinsicSize.Max)) { AndroidEyebrow(text = label) }
            }
        }
        compose.waitForIdle()
        assertEquals(1, counter.compositions("AndroidEyebrow"))
        assertTrue(counter.measures("AndroidEyebrow") > 0)
        assertTrue(counter.placements("AndroidEyebrow") > 0)
        assertTrue(counter.intrinsics("AndroidEyebrow") > 0)
        val measured = counter.measures("AndroidEyebrow")
        val frames = counter.layoutFrames()
        assertTrue(frames > 0)

        label = "Side B"
        compose.waitForIdle()
        assertEquals(2, counter.compositions("AndroidEyebrow"))
        // The theme reads nothing the label changed, so Compose skipped it.
        assertEquals(1, counter.compositions("TestTheme"))
        assertTrue(counter.measures("AndroidEyebrow") > measured)
        assertTrue(counter.layoutFrames() > frames)
    }

    @Test
    fun aCountedPositionCallbackReportsEachRun() {
        var runs = 0
        compose.setContent {
            Box(Modifier.size(10.dp).countsOnSizeChanged("Probe") { runs++ })
        }
        compose.waitForIdle()
        assertEquals(1, runs)
        assertEquals(1, counter.positionCallbacks("Probe"))
    }

    @Test
    fun theCounterKeysOurFunctionsByName() {
        assertEquals("AlbumRow", WorkCounter.functionName("fm.bae.app.ui.library.AlbumRow (AlbumRow.kt:40)"))
        assertNull(WorkCounter.functionName("fm.bae.app.ui.BaeTheme.<anonymous> (BaeTheme.kt:98)"))
        assertNull(WorkCounter.functionName("androidx.compose.material3.MaterialTheme (MaterialTheme.kt:59)"))
    }
}
