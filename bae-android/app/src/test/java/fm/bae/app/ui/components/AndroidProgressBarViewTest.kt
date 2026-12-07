package fm.bae.app.ui.components

import android.app.Activity
import android.app.Application
import android.os.Looper
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.FrameLayout
import androidx.compose.ui.graphics.Color
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.GLIDE_MILLIS
import fm.bae.fastvalues.LatestStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.time.Duration

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidProgressBarViewTest {
    @Test
    fun aKeyWithoutProgressReportsNoPercentage() {
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication(), BugReports())
        bar.follow(LatestStream.written<Double>().source("transfer"))
        val info = AccessibilityNodeInfo()
        bar.onInitializeAccessibilityNodeInfo(info)
        assertNull(info.rangeInfo)
    }

    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun aMovingBarCrossesAndAsksForNoFrame() {
        setTestAnimatorScale(1f)
        val (_, bar) = shownMoving()
        assertTrue("the piece crosses", bar.crossing.isLooping)
        assertNoFrameAsked()
    }

    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun theCrossingRestsWhileAnimationsAreOff() {
        setTestAnimatorScale(0f)
        val (_, bar) = shownMoving()
        assertFalse("the piece rests", bar.crossing.isLooping)

        setTestAnimatorScale(1f)
        idle()
        assertTrue("the piece crosses once animations are on", bar.crossing.isLooping)

        setTestAnimatorScale(0f)
        idle()
        assertFalse("the piece rests again", bar.crossing.isLooping)
    }

    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    fun aHiddenRemovedOrCountingBarStopsTheCrossing() {
        setTestAnimatorScale(1f)
        val (frame, bar) = shownMoving()

        bar.visibility = View.GONE
        assertFalse("a hidden bar's piece rests", bar.crossing.isLooping)
        bar.visibility = View.VISIBLE
        assertTrue("a shown bar's piece crosses again", bar.crossing.isLooping)

        bar.showFraction(0.5f)
        assertFalse("a bar that counts has no crossing", bar.crossing.isLooping)
        bar.showMoving()
        assertTrue("the piece crosses again", bar.crossing.isLooping)

        frame.removeView(bar)
        assertFalse("a removed bar's piece rests", bar.crossing.isLooping)
    }

    /** A new fraction moves the filled part and the rest of the track, and asks for no layout. */
    @Test
    fun aFractionMovesThePartsWithoutALayout() {
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication(), BugReports())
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
        val bar = AndroidProgressBarView(RuntimeEnvironment.getApplication(), BugReports())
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

    /** A moving bar in a window, after the window's first frames. */
    private fun shownMoving(): Pair<FrameLayout, AndroidProgressBarView> {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val frame = FrameLayout(activity).also { activity.setContentView(it) }
        val bar = AndroidProgressBarView(activity, BugReports()).apply { applyAccent(Color.Red) }
        frame.addView(bar, FrameLayout.LayoutParams(BAR_WIDTH, FrameLayout.LayoutParams.WRAP_CONTENT))
        bar.showMoving()
        idle()
        assertTrue("the bar is in a window", bar.isAttachedToWindow)
        return frame to bar
    }

    private fun idle() = shadowOf(Looper.getMainLooper()).idleFor(FIRST_FRAMES)

    /** The bar's crossing: the one looping drawing in it. */
    private val AndroidProgressBarView.crossing: LoopingVectorView get() = loopingViews(this).single()

    private companion object {
        const val BAR_WIDTH = 200
        val FRAME: Duration = Duration.ofMillis(20)
        val FIRST_FRAMES: Duration = Duration.ofMillis(100)
    }
}
