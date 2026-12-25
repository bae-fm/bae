package fm.bae.app.ui.playback

import android.app.Application
import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.unit.LayoutDirection
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Playback controls follow time and level, not text, so they keep their order in Arabic and Hebrew. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class PlaybackDirectionTest {
    @get:Rule
    val compose = createComposeRule()

    private lateinit var root: View

    @Test
    fun theTransportKeepsItsOrderFromRightToLeft() {
        showFromRightToLeft { AndroidTransport(false, false, {}, {}, {}, full = true) }

        val lefts =
            listOf("Previous", "Play", "Next").map {
                compose
                    .onNodeWithContentDescription(it)
                    .fetchSemanticsNode()
                    .boundsInRoot.left
            }
        assertEquals(lefts.sorted(), lefts)
    }

    @Test
    fun muteStaysLeftOfTheVolumeFromRightToLeft() {
        showFromRightToLeft { AndroidVolumeRow(0.7f, false, {}, {}, {}) }

        val mute = compose.onNodeWithContentDescription("Mute").fetchSemanticsNode().boundsInRoot
        val slider = compose.runOnIdle { only<SeekLineView>(root).xInWindow() }
        assertTrue("Mute at ${mute.left}, the slider at $slider", mute.left < slider)
    }

    @Test
    fun theSeekBarRunsFromTheLeftFromRightToLeft() {
        val seeks = mutableListOf<Double>()
        showFromRightToLeft {
            AndroidSeekBar(
                line = null,
                buffered = null,
                words = SeekBarWords({ _, _ -> SeekBarState(0.0, null, null, seekable = true) }, { _, _ -> null }),
                onSeekRatio = { seeks.add(it) },
                onToggleRemaining = {},
            )
        }

        compose.runOnIdle {
            val bar = only<PlaybackProgressView>(root)
            assertTrue(bar.leadingTextView.x <= bar.seekLine.x)
            assertTrue(bar.seekLine.x < bar.trailingTextView.x)
            touch(bar.seekLine, MotionEvent.ACTION_DOWN, 0.1)
            touch(bar.seekLine, MotionEvent.ACTION_UP, 0.1)
        }

        assertEquals(1, seeks.size)
        assertEquals(0.1, seeks.single(), 0.01)
    }

    private fun showFromRightToLeft(content: @Composable () -> Unit) {
        compose.setContent {
            root = LocalView.current
            TestTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    content()
                }
            }
        }
        compose.waitForIdle()
    }

    /** A touch of [action] on [line], [fraction] of the way along its track from the left. */
    private fun touch(
        line: SeekLineView,
        action: Int,
        fraction: Double,
    ) {
        val x = line.paddingLeft + fraction * line.lineWidth
        val now = SystemClock.uptimeMillis()
        val event = MotionEvent.obtain(now, now, action, x.toFloat(), line.height / 2f, 0)
        line.dispatchTouchEvent(event)
        event.recycle()
    }

    private fun View.xInWindow(): Int = IntArray(2).also(::getLocationInWindow)[0]

    private inline fun <reified V : View> only(below: View): V =
        checkNotNull(views(below).filterIsInstance<V>().singleOrNull()) { "one ${V::class.simpleName} shows" }

    private fun views(below: View): Sequence<View> =
        sequence {
            yield(below)
            if (below is ViewGroup) {
                for (index in 0 until below.childCount) yieldAll(views(below.getChildAt(index)))
            }
        }
}
