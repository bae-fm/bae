package fm.bae.app.ui.playback

import android.app.Application
import android.view.MotionEvent
import android.view.View
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.LayoutDirection
import builds.shots.ElementList
import builds.shots.ReadingOrder
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.shots.settleInBaeLook
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Playback controls follow time and level, not text, so they keep their order in Arabic and Hebrew. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
// Without the platform's own graphics, Compose finds no node but the screen's root to sort for TalkBack.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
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
    fun theTransportIsReadFromPreviousToNextFromRightToLeft() {
        // In Arabic and Hebrew the app is laid out from right to left down to its root. TalkBack sorts what a group
        // contains by the group's direction, and the test's root runs from left to right: the group here stands for
        // the app's.
        val screenOrder =
            showFromRightToLeft {
                Box(modifier = Modifier.semantics { isTraversalGroup = true }) {
                    AndroidTransport(false, false, {}, {}, {}, full = true)
                }
            }

        val tree = compose.onRoot().fetchSemanticsNode()
        val elements =
            ElementList
                .of(
                    "android.test.transport-order",
                    tree,
                    embedded = emptyList(),
                    unmerged = compose.onRoot(useUnmergedTree = true).fetchSemanticsNode(),
                    reading = ReadingOrder.of(tree.root as View, screenOrder),
                ).getJSONArray("elements")
        val labels =
            (0 until elements.length())
                .map { elements.getJSONObject(it) }
                .filterNot { it.isNull("label") }
                .map { it.getString("label") }

        assertEquals(listOf("Previous", "Play", "Next"), labels)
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
            bar.seekLine.touch(MotionEvent.ACTION_DOWN, 0.1)
            bar.seekLine.touch(MotionEvent.ACTION_UP, 0.1)
        }

        assertEquals(1, seeks.size)
        assertEquals(0.1, seeks.single(), 0.01)
    }

    private fun showFromRightToLeft(content: @Composable () -> Unit) =
        compose.settleInBaeLook {
            root = LocalView.current
            TestTheme {
                CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                    content()
                }
            }
        }

    private fun View.xInWindow(): Int = IntArray(2).also(::getLocationInWindow)[0]
}
