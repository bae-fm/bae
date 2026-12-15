package fm.bae.app.ui.playback

import android.app.Activity
import android.content.Context
import android.os.Looper
import android.widget.FrameLayout
import androidx.test.core.app.ApplicationProvider
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.ui.components.assertNoFrameAsked
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.time.Duration

// A window becomes visible, and tells its views they are shown, only under native graphics.
@GraphicsMode(GraphicsMode.Mode.NATIVE)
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
        val (frame, arc) = shown(PlayPauseSize.BAR)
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
        val (_, arc) = shown(PlayPauseSize.FULL)
        assertTrue("the arc is out to turn", arc.isTurning)
        assertFalse("the arc's drawing rests", arc.isLooping)
    }

    /** The bar's arc drawing is as large as the bar's box, so its 2.5dp stroke is 2.5dp on screen. */
    @Test
    fun theBarsArcIsItsBox() = assertArcIsItsBox(PlayPauseSize.BAR)

    /** The full player's arc drawing is as large as its box. */
    @Test
    fun theFullPlayersArcIsItsBox() = assertArcIsItsBox(PlayPauseSize.FULL)

    private fun assertArcIsItsBox(size: PlayPauseSize) {
        val context = ApplicationProvider.getApplicationContext<Context>()
        val box = Math.round(size.box.value * context.resources.displayMetrics.density)
        val drawing = checkNotNull(context.getDrawable(size.arc))
        assertEquals(box, drawing.intrinsicWidth)
        assertEquals(box, drawing.intrinsicHeight)
    }

    private fun shown(size: PlayPauseSize): Pair<FrameLayout, StorageWaitArcView> {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val frame = FrameLayout(activity).also { activity.setContentView(it) }
        val arc = StorageWaitArcView(activity, size.arc, BugReports())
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
