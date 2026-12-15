package fm.bae.app.ui.components

import android.app.Activity
import android.os.Looper
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import androidx.core.view.children
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.R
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

/**
 * A looping drawing starts its animated vector while it is shown in a window and the system's animations are on,
 * and asks the main thread for no frame while it loops: the render thread plays it.
 *
 * The test runs under native graphics, the only mode in which a window becomes visible and tells its views they
 * are shown.
 */
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class LoopingVectorViewTest {
    @Test
    fun aShownDrawingLoopsAndAsksForNoFrame() {
        setTestAnimatorScale(1f)
        val (_, view) = shown()
        assertTrue("the drawing loops", view.isLooping)
        assertNoFrameAsked()
    }

    @Test
    fun theDrawingRestsWhileAnimationsAreOff() {
        setTestAnimatorScale(0f)
        val (_, view) = shown()
        assertFalse("the drawing rests", view.isLooping)

        setTestAnimatorScale(1f)
        idle()
        assertTrue("the drawing loops once animations are on", view.isLooping)

        setTestAnimatorScale(0f)
        idle()
        assertFalse("the drawing rests again", view.isLooping)
    }

    @Test
    fun aHiddenOrRemovedDrawingRests() {
        setTestAnimatorScale(1f)
        val (frame, view) = shown()

        view.visibility = View.GONE
        assertFalse("a hidden drawing rests", view.isLooping)
        view.visibility = View.VISIBLE
        assertTrue("a shown drawing loops again", view.isLooping)

        frame.removeView(view)
        assertFalse("a removed drawing rests", view.isLooping)
    }

    /** A looping drawing, the gallery's loading tile, in a window, after the window's first frames. */
    private fun shown(): Pair<FrameLayout, LoopingVectorView> {
        val activity = Robolectric.buildActivity(Activity::class.java).setup().get()
        val frame = FrameLayout(activity).also { activity.setContentView(it) }
        val view = LoopingVectorView(activity, R.drawable.gallery_tile_pulse, BugReports(), fill = true)
        frame.addView(view, FrameLayout.LayoutParams(SIDE, SIDE))
        idle()
        assertTrue("the drawing is in a window", view.isAttachedToWindow)
        return frame to view
    }

    private fun idle() = shadowOf(Looper.getMainLooper()).idleFor(FIRST_FRAMES)

    private companion object {
        const val SIDE = 100
        val FIRST_FRAMES: Duration = Duration.ofMillis(100)
    }
}

/** Fails when the main thread has a frame, or any other work, waiting: nothing on it plays the loop. */
internal fun assertNoFrameAsked() {
    val looper = shadowOf(Looper.getMainLooper())
    looper.idleFor(Duration.ofMillis(100))
    assertEquals("the main thread has no work waiting", Duration.ZERO, looper.nextScheduledTaskTime)
}

/** The looping drawings under [view], such as a screen's content. */
internal fun loopingViews(view: View): List<LoopingVectorView> =
    generateSequence(listOf(view)) { level -> level.flatMap { (it as? ViewGroup)?.children?.toList() ?: emptyList() }.ifEmpty { null } }
        .flatten()
        .filterIsInstance<LoopingVectorView>()
        .toList()
