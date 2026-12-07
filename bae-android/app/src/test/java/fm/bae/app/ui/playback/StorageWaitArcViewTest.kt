package fm.bae.app.ui.playback

import android.app.Activity
import android.os.Looper
import android.widget.FrameLayout
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.components.assertNoFrameAsked
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import java.time.Duration

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class StorageWaitArcViewTest {
    /**
     * The screen reader reads the arc's label, and the arc turns while it is in a window, with no frame asked of the
     * main thread, and stops when the test removes it.
     */
    @Test
    fun theArcTurnsWhileItIsShown() {
        setTestAnimatorScale(1f)
        val (frame, arc) = shown(StorageWaitArcSize.BAR)
        assertEquals("waiting", arc.contentDescription)
        assertTrue("the arc turns", arc.isTurning)
        assertTrue("the arc's drawing loops", arc.isLooping)
        assertNoFrameAsked()

        frame.removeView(arc)
        assertFalse(arc.isTurning)
        assertFalse(arc.isLooping)
    }

    @Test
    fun theArcHoldsStillWhileAnimationsAreOff() {
        setTestAnimatorScale(0f)
        val (_, arc) = shown(StorageWaitArcSize.FULL)
        assertTrue("the arc is out to turn", arc.isTurning)
        assertFalse("the arc's drawing rests", arc.isLooping)
    }

    /** Each size's drawing is as large as its box, so its 2.5dp stroke is 2.5dp on screen. */
    @Test
    fun eachSizesDrawingIsItsBox() {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val density = activity.resources.displayMetrics.density
        for (size in StorageWaitArcSize.entries) {
            val drawing = checkNotNull(activity.getDrawable(size.loop))
            assertEquals(size.name, Math.round(size.box.value * density), drawing.intrinsicWidth)
            assertEquals(size.name, Math.round(size.box.value * density), drawing.intrinsicHeight)
        }
    }

    private fun shown(size: StorageWaitArcSize): Pair<FrameLayout, StorageWaitArcView> {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val frame = FrameLayout(activity).also { activity.setContentView(it) }
        val arc = StorageWaitArcView(activity, size)
        arc.style(color = 0, label = "waiting")
        frame.addView(arc)
        // The window attaches its views on its first frame.
        shadowOf(Looper.getMainLooper()).idleFor(FIRST_FRAMES)
        assertTrue("the arc is on screen", arc.isAttachedToWindow)
        return frame to arc
    }

    private companion object {
        val FIRST_FRAMES: Duration = Duration.ofMillis(100)
    }
}
