package fm.bae.fastvalues

import android.os.SystemClock
import android.view.Choreographer
import kotlin.math.ceil
import kotlin.math.floor

/** How long a glide lasts, in milliseconds: the time between two values of one key. */
const val GLIDE_MILLIS = 250L

/**
 * One edge a View glides to each fast value it is handed, in pixels along the
 * View: over [GLIDE_MILLIS], from where the edge shows now. Android runs no
 * animation on its compositor by itself, so the glide asks for a Choreographer
 * frame callback only at the time the edge reaches the next device pixel, and
 * [move] sets the View's `translationX` or `scaleX` there; it asks for none
 * once the edge arrives. A value during a glide starts its glide from where
 * the last one has got to.
 */
class PixelGlide(
    private val move: (Float) -> Unit,
) : Choreographer.FrameCallback {
    /** Where the edge shows now, in pixels. */
    var shown = 0f
        private set

    /** The glide running, if any: from where, to where, and when it started, in `SystemClock.uptimeMillis`. */
    private class Glide(
        val from: Float,
        val to: Float,
        val startMillis: Long,
    )

    private var glide: Glide? = null

    /** Move the edge to [target]: a pushed value glides there from where the edge shows; any other shows at once. */
    fun moveTo(
        target: Float,
        arrival: FastValueArrival,
    ) {
        stop()
        if (arrival != FastValueArrival.PUSHED || target == shown) {
            show(target)
            return
        }
        val glide = Glide(shown, target, SystemClock.uptimeMillis())
        this.glide = glide
        postNextPixel(glide, glide.startMillis)
    }

    /** End the glide where it has got to, asking for no more frames. */
    fun stop() {
        if (glide != null) Choreographer.getInstance().removeFrameCallback(this)
        glide = null
    }

    override fun doFrame(frameTimeNanos: Long) {
        val glide = glide ?: return
        val now = SystemClock.uptimeMillis()
        val elapsed = now - glide.startMillis
        if (elapsed >= GLIDE_MILLIS) {
            this.glide = null
            show(glide.to)
            return
        }
        show(glide.from + (glide.to - glide.from) * elapsed / GLIDE_MILLIS)
        postNextPixel(glide, now)
    }

    /** Ask for the frame at which the edge reaches its next whole pixel toward the glide's end, or the end itself. */
    private fun postNextPixel(
        glide: Glide,
        nowMillis: Long,
    ) {
        val (from, to) = glide.from to glide.to
        val next = if (to > from) minOf(floor(shown) + 1f, to) else maxOf(ceil(shown) - 1f, to)
        val reachMillis = glide.startMillis + ceil((next - from) / (to - from) * GLIDE_MILLIS).toLong()
        Choreographer.getInstance().postFrameCallbackDelayed(this, (reachMillis - nowMillis).coerceAtLeast(0L))
    }

    private fun show(edge: Float) {
        shown = edge
        move(edge)
    }
}
