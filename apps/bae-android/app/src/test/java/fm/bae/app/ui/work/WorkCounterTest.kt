package fm.bae.app.ui.work

import android.app.Application
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidEyebrow
import org.junit.After
import org.junit.Assert.assertEquals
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
    fun eachRootNodeIsAnInstance() {
        compose.setContent {
            TestTheme {
                Column {
                    AndroidEyebrow(text = "Side A")
                    AndroidEyebrow(text = "Side B")
                }
            }
        }
        compose.waitForIdle()
        assertEquals(2, counter.instances("AndroidEyebrow"))
    }

    @Test
    fun aRunInsideAnotherOfOursIsNotOneThatStartedOnItsOwn() {
        var read by mutableStateOf(0)
        compose.setContent { ReadsItself { read } }
        compose.waitForIdle()
        assertEquals(0, counter.ownCompositions("ReadsItself"))
        assertEquals(1, counter.compositions("ReadsItself"))

        read = 1
        compose.waitForIdle()

        assertEquals(2, counter.compositions("ReadsItself"))
        assertEquals(1, counter.ownCompositions("ReadsItself"))
    }

    @Test
    fun aFormThatCallsTheOtherFormOfItsNameIsOneRun() {
        compose.setContent { TwoForms() }
        compose.waitForIdle()

        assertEquals(1, counter.compositions("TwoForms"))
    }

    @Test
    fun aNodeInADialogsWindowIsADialogInstance() {
        compose.setContent {
            TestTheme {
                AndroidEyebrow(text = "Side A")
                Dialog(onDismissRequest = {}) { AndroidEyebrow(text = "Side B") }
            }
        }
        compose.waitForIdle()

        assertEquals(2, counter.instances("AndroidEyebrow"))
        assertEquals(1, counter.dialogInstances("AndroidEyebrow"))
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
}

@Composable
private fun ReadsItself(value: () -> Int) {
    value()
}

@Composable
private fun TwoForms() {
    TwoForms(width = 1)
}

@Composable
private fun TwoForms(width: Int) {
    Box(Modifier.size(width.dp))
}
