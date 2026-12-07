package fm.bae.app.ui.components

import android.app.Activity
import android.app.Application
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.ui.graphics.Color
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.setTestBatterySaver
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.GLIDE_MILLIS
import fm.bae.fastvalues.LatestStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowChoreographer
import org.robolectric.shadows.ShadowLooper
import org.robolectric.shadows.ShadowSystemClock
import java.time.Duration
import java.util.concurrent.FutureTask
import java.util.concurrent.TimeUnit

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidProgressBarViewTest {
    @Test
    fun aKeyWithoutProgressReportsNoPercentage() {
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication())
        bar.follow(LatestStream.written<Double>().source("transfer"))
        val info = AccessibilityNodeInfo()
        bar.onInitializeAccessibilityNodeInfo(info)
        assertNull(info.rangeInfo)
    }

    @Test
    @Config(sdk = [32], application = Application::class)
    fun aHiddenBarSchedulesNoAnimationFrames() {
        Robolectric.buildActivity(Activity::class.java).setup().use { activity ->
            val bar = AndroidProgressBarView(activity.get()).apply { visibility = View.GONE }
            activity.get().setContentView(bar)
            val main = shadowOf(Looper.getMainLooper())
            attach(bar, main)
            setTestAnimatorScale(1f)
            while (ShadowChoreographer.getNextVsyncTimeNanos() != 0L) drawNextFrame(main)

            bar.showMoving()
            assertEquals(0L, ShadowChoreographer.getNextVsyncTimeNanos())
        }
    }

    @Test
    fun anAttachedBarFollowsAnimatorScaleChangesFromOffTheMainThread() {
        Robolectric.buildActivity(Activity::class.java).setup().use { activity ->
            val bar = AndroidProgressBarView(activity.get())
            bar.applyAccent(Color.Red)
            activity.get().setContentView(bar)
            val main = shadowOf(Looper.getMainLooper())
            attach(bar, main)

            setTestAnimatorScale(0f)
            bar.showMoving()
            val rest = bar.crossingOffset
            drawNextFrame(main)
            drawNextFrame(main)
            assertEquals(rest, bar.crossingOffset, 0f)

            changeScaleOffMain(1f)
            // The first frame starts the crossing and the later ones move the piece.
            drawNextFrame(main)
            drawNextFrame(main)
            drawNextFrame(main)
            assertNotEquals(rest, bar.crossingOffset)

            changeScaleOffMain(0f)
            main.idle()
            assertEquals(rest, bar.crossingOffset, 0f)
        }
    }

    @Test
    @Config(sdk = [32], application = Application::class)
    fun anOlderAndroidBarResumesWhenTheSettingArrivesBeforeTheAnimatorScale() {
        Robolectric.buildActivity(Activity::class.java).setup().use { activity ->
            val bar = AndroidProgressBarView(activity.get())
            bar.applyAccent(Color.Red)
            activity.get().setContentView(bar)
            val main = shadowOf(Looper.getMainLooper())
            attach(bar, main)
            val resolver = activity.get().contentResolver

            setTestAnimatorScale(0f)
            Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
            bar.showMoving()
            val rest = bar.crossingOffset

            Settings.Global.putFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
            // The Robolectric settings shadow applies both changes at once. Deliver the system's scale later.
            setTestAnimatorScale(0f)
            main.idle()
            setTestAnimatorScale(1f)
            drawNextFrame(main)
            drawNextFrame(main)
            drawNextFrame(main)

            assertNotEquals(rest, bar.crossingOffset)
        }
    }

    @Test
    @Config(sdk = [32], application = Application::class)
    fun anOlderAndroidBarFollowsBatterySaverChanges() {
        Robolectric.buildActivity(Activity::class.java).setup().use { controller ->
            val activity = controller.get()
            val bar = AndroidProgressBarView(activity)
            bar.applyAccent(Color.Red)
            activity.setContentView(bar)
            val main = shadowOf(Looper.getMainLooper())
            attach(bar, main)
            Settings.Global.putFloat(activity.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)

            setTestBatterySaver(activity, true)
            bar.showMoving()
            val rest = bar.crossingOffset
            drawNextFrame(main)
            drawNextFrame(main)
            assertEquals(rest, bar.crossingOffset, 0f)

            setTestBatterySaver(activity, false)
            drawNextFrame(main)
            drawNextFrame(main)
            assertNotEquals(rest, bar.crossingOffset)

            setTestBatterySaver(activity, true)
            main.idle()
            assertEquals(rest, bar.crossingOffset, 0f)
        }
    }

    /** A new fraction moves the filled part and the rest of the track, and asks for no layout. */
    @Test
    fun aFractionMovesThePartsWithoutALayout() {
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication())
        bar.measure(
            View.MeasureSpec.makeMeasureSpec(200, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED),
        )
        bar.layout(0, 0, bar.measuredWidth, bar.measuredHeight)

        // The track's parts are the rest of the track, the filled part, the moving piece and the stop dot.
        val rest = bar.getChildAt(0)
        val filled = bar.getChildAt(1)

        bar.showFraction(0.25f)
        assertEquals(50f, filled.translationX + filled.width, 0.01f)
        assertTrue(rest.translationX > 50f)
        bar.layout(0, 0, bar.measuredWidth, bar.measuredHeight)

        bar.showFraction(0.5f)
        assertEquals(100f, filled.translationX + filled.width, 0.01f)
        assertFalse(bar.isLayoutRequested)
    }

    /** A pushed fraction glides the filled part's end from where it shows to the new end over a quarter second. */
    @Test
    fun aPushedFractionGlidesTheFilledEnd() {
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication())
        bar.measure(
            View.MeasureSpec.makeMeasureSpec(200, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED),
        )
        bar.layout(0, 0, bar.measuredWidth, bar.measuredHeight)
        val filled = bar.getChildAt(1)
        val main = shadowOf(Looper.getMainLooper())

        bar.showFraction(0.25f)
        bar.showFraction(0.75f, FastValueArrival.PUSHED)
        assertEquals(50f, filled.translationX + filled.width, 0.01f)

        // Each frame runs at or after the time its pixel is due, so by half time the end is past its start and at
        // most halfway.
        main.idleFor(Duration.ofMillis(GLIDE_MILLIS / 2))
        val reached = filled.translationX + filled.width
        assertTrue("partway along: $reached", reached > 50f && reached <= 100f)

        // A share pushed during the glide starts from where the end has got to.
        bar.showFraction(0.2f, FastValueArrival.PUSHED)
        assertEquals(reached, filled.translationX + filled.width, 0f)
        main.idleFor(FRAME)
        val after = filled.translationX + filled.width
        assertTrue("the end moves back from where it had got to: $after", after <= reached && after > 40f)
        main.idleFor(Duration.ofMillis(GLIDE_MILLIS) + FRAME)
        assertEquals(40f, filled.translationX + filled.width, 0.01f)
        assertFalse(bar.isLayoutRequested)
    }

    private fun attach(
        bar: AndroidProgressBarView,
        main: ShadowLooper,
    ) {
        drawNextFrame(main)
        assertTrue(bar.isAttachedToWindow)
    }

    private fun drawNextFrame(main: ShadowLooper) {
        main.idle()
        val nextFrame = ShadowChoreographer.getNextVsyncTimeNanos()
        if (nextFrame == 0L) return
        val uptime = TimeUnit.MILLISECONDS.toNanos(SystemClock.uptimeMillis())
        ShadowSystemClock.advanceBy(Duration.ofNanos((nextFrame - uptime).coerceAtLeast(0L)))
        main.idle()
    }

    private fun changeScaleOffMain(scale: Float) {
        val change = FutureTask { setTestAnimatorScale(scale) }
        Thread(change).start()
        change.get(5, TimeUnit.SECONDS)
    }

    private companion object {
        val FRAME: Duration = Duration.ofMillis(20)
    }
}
