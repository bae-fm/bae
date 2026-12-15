package fm.bae.fastvalues

import android.os.Looper
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowChoreographer
import java.time.Duration

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class PixelGlideTest {
    private val looper = shadowOf(Looper.getMainLooper())
    private val moves = mutableListOf<Float>()
    private val glide = PixelGlide({ moves += it })

    /**
     * Frames come on the looper's clock, as a display paces them. Unpaced, Robolectric runs each frame as soon
     * as one is asked for and moves the clock on a frame, so a whole glide runs within one idle.
     */
    @Before
    fun paceFrames() {
        ShadowChoreographer.setPaused(true)
        ShadowChoreographer.setFrameDelay(Duration.ofMillis(16))
    }

    @Test
    fun aPushedValueMovesTheEdgeOnlyAtEachNewPixelAndStopsAtItsTarget() {
        glide.moveTo(0f, FastValueArrival.CURRENT)
        moves.clear()

        glide.moveTo(10f, FastValueArrival.PUSHED)
        assertTrue("a pushed value does not jump: $moves", moves.isEmpty())
        repeat(300) { looper.idleFor(MILLI) }

        assertEquals(10f, moves.last(), 0f)
        assertTrue("one frame for each of the 10 pixels: $moves", moves.size <= 11)
        moves.zipWithNext().dropLast(1).forEach { (before, after) ->
            assertTrue("each frame reaches a new pixel: $moves", after - before >= PIXEL_SLACK)
        }
        val count = moves.size
        repeat(100) { looper.idleFor(MILLI) }
        assertEquals("an edge that arrived asks for no frame", count, moves.size)
    }

    @Test
    fun aValueDuringAGlideStartsFromWhereTheEdgeHasGot() {
        glide.moveTo(0f, FastValueArrival.CURRENT)
        glide.moveTo(100f, FastValueArrival.PUSHED)
        repeat(125) { looper.idleFor(MILLI) }
        val reached = glide.shown
        assertTrue("partway along: $reached", reached > 0f && reached < 100f)
        moves.clear()

        glide.moveTo(0f, FastValueArrival.PUSHED)
        repeat(50) { if (moves.isEmpty()) looper.idleFor(MILLI) }

        assertTrue(
            "the new glide moves back from where the last one got to: $reached, then $moves",
            moves.first() < reached && moves.first() > reached - FIRST_FRAME_PIXELS,
        )
    }

    @Test
    fun aCurrentValueShowsAtOnce() {
        glide.moveTo(0f, FastValueArrival.CURRENT)
        glide.moveTo(100f, FastValueArrival.PUSHED)
        moves.clear()

        glide.moveTo(40f, FastValueArrival.CURRENT)
        repeat(300) { looper.idleFor(MILLI) }

        assertEquals(listOf(40f), moves)
    }

    private companion object {
        val MILLI: Duration = Duration.ofMillis(1)

        /** How far short of a whole pixel a frame's edge may fall from its frame time's rounding to the millisecond. */
        const val PIXEL_SLACK = 0.95f

        /** The most a 100-pixel glide moves before its first frame runs, a frame after its first pixel is due. */
        const val FIRST_FRAME_PIXELS = 10f
    }
}
