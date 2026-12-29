package fm.bae.app.ui.components

import android.app.Application
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.lifecycle.Lifecycle
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.ring
import fm.bae.app.ui.work.WorkCounter
import fm.bae.fastvalues.LatestStream
import fm.bae.fastvalues.streamKey
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeActivityLine
import java.time.Duration

/** How the progress ring's layers move: with time while it turns, and with each share its stream hands it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidProgressRingTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun theArcTurnsOnceIn800Milliseconds() {
        setTestAnimatorScale(1f)
        // With the clock in the test's hands, a motion that never ends runs.
        compose.mainClock.autoAdvance = false
        compose.setContent { TestTheme { AndroidProgressRing(RingShare.Turning) } }
        compose.mainClock.advanceTimeBy(100)
        val ring = checkNotNull(compose.ring())
        val from = ring.turn

        compose.mainClock.advanceTimeBy(400)

        assertEquals(180f, (ring.turn - from).mod(360f), 1f)
    }

    @Test
    fun theArcAdvancesAStepEach300MillisecondsWhileAnimationsAreOff() {
        setTestAnimatorScale(0f)
        compose.mainClock.autoAdvance = false
        compose.setContent { TestTheme { AndroidProgressRing(RingShare.Turning) } }
        val ring = checkNotNull(compose.ring())
        assertEquals(0f, ring.turn, 0f)

        compose.mainClock.advanceTimeBy(300)
        assertEquals(45f, ring.turn, 0f)
        compose.mainClock.advanceTimeBy(300)
        assertEquals(90f, ring.turn, 0f)
    }

    @Test
    fun theArcTakesNoStepWhileItsActivityIsStopped() {
        setTestAnimatorScale(0f)
        compose.mainClock.autoAdvance = false
        compose.setContent { TestTheme { AndroidProgressRing(RingShare.Turning) } }
        val ring = checkNotNull(compose.ring())

        compose.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        compose.mainClock.advanceTimeBy(3_000)
        assertEquals(0f, ring.turn, 0f)

        compose.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)
        compose.mainClock.advanceTimeBy(300)
        assertEquals(45f, ring.turn, 0f)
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
}
