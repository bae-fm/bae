package fm.bae.app.ui.components

import android.app.Application
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import androidx.activity.ComponentActivity
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.core.view.children
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.ring
import fm.bae.app.ui.work.WorkCounter
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.streamKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import uniffi.bae_bridge.BridgeActivityLine
import java.time.Duration

/**
 * How the progress ring moves: its arc with time while it turns, and its layers with each share its stream hands it.
 * The test runs under native graphics, the only mode in which a window becomes visible and tells its views they are
 * shown.
 */
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidProgressRingTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun theArcLoopsWhileItIsOutAndAsksForNoFrame() {
        setTestAnimatorScale(1f)
        show(RingShare.Turning)

        assertTrue("the arc loops", arc().isLooping)
        assertNoFrameAsked()
    }

    @Test
    fun aRingWithAShareContainsNoView() {
        var content by mutableStateOf<RingShare>(RingShare.Fixed(0.4))
        compose.setContent { TestTheme { AndroidProgressRing(content) } }
        idle()
        assertEquals(emptyList<View>(), androidViews())

        content = RingShare.Turning
        idle()
        assertEquals(listOf<View>(arc()), androidViews())

        content = RingShare.Fixed(0.4)
        idle()
        assertEquals(emptyList<View>(), androidViews())
    }

    @Test
    fun theArcAdvancesAStepEach300MillisecondsWhileAnimationsAreOff() {
        setTestAnimatorScale(0f)
        show(RingShare.Turning)
        val arc = arc()
        assertFalse("the arc's drawing rests", arc.isLooping)
        assertEquals(0f, arc.rotation, 0f)

        idle(300)
        assertEquals(45f, arc.rotation, 0f)
        idle(300)
        assertEquals(90f, arc.rotation, 0f)
    }

    /** Android hides a stopped activity's window, which Robolectric leaves shown, so the test hides it. */
    @Test
    fun theArcTakesNoStepWhileItsWindowIsHidden() {
        setTestAnimatorScale(0f)
        show(RingShare.Turning)
        val arc = arc()

        compose.runOnUiThread { compose.activity.window.decorView.visibility = View.INVISIBLE }
        idle(3_000)
        assertEquals(0f, arc.rotation, 0f)

        compose.runOnUiThread { compose.activity.window.decorView.visibility = View.VISIBLE }
        idle(300)
        assertEquals(45f, arc.rotation, 0f)
    }

    @Test
    fun aPushedShareGlidesTheStrokeThereWithNothingComposedOrLaidOut() {
        val line = BridgeActivityLine.PINS
        val bars = LatestStream.activityBars(mapOf(line to 0.25))
        compose.setContent {
            TestTheme {
                AndroidProgressRing(RingShare.Followed(bars.source(line.streamKey), turnsWithoutShare = true))
            }
        }
        val ring = checkNotNull(compose.ring())
        assertEquals(90f, ring.sweep, 1f)

        val counter = WorkCounter.start { compose.mainClock.currentTime }
        try {
            compose.runOnUiThread { bars.write(line.streamKey, 0.75) }
            // Half of the glide, which lasts until the stream's next value is due.
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(125))
            assertTrue("the stroke is on its way, at ${ring.sweep}", ring.sweep > 91f && ring.sweep < 269f)
            shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(175))
            compose.waitForIdle()
        } finally {
            WorkCounter.stop()
        }

        assertEquals(270f, ring.sweep, 1f)
        assertEquals(emptyMap<String, Int>(), counter.compositions())
        assertEquals(emptySet<String>(), counter.laidOut())
    }

    private fun show(content: RingShare) {
        compose.setContent { TestTheme { AndroidProgressRing(content) } }
        idle()
    }

    /** Runs the main thread for [millis], by default long enough for the window's first frames. */
    private fun idle(millis: Long = 100) {
        shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(millis))
        compose.waitForIdle()
    }

    /** The views that Compose's `AndroidView`s put in the content. */
    private fun androidViews(): List<View> =
        generateSequence(listOf<View>(compose.activity.findViewById(android.R.id.content))) { level ->
            level.flatMap { (it as? ViewGroup)?.children?.toList() ?: emptyList() }.ifEmpty { null }
        }.flatten()
            .filter { it.javaClass.simpleName == "AndroidViewsHandler" }
            .flatMap { (it as ViewGroup).children }
            .map { (it as ViewGroup).children.single() }
            .toList()

    private fun arc(): ProgressRingArcView = androidViews().single() as ProgressRingArcView
}
