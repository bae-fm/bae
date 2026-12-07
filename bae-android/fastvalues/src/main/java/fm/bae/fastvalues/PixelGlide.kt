package fm.bae.fastvalues

import android.view.Choreographer
import kotlin.math.ceil
import kotlin.math.floor

/** How long a glide lasts: the time between two values of one key. */
const val GLIDE_NANOS = 250_000_000L

private const val NANOS_PER_MILLI = 1_000_000L

/**
 * One edge a View glides to each fast value it is handed, in pixels along the
 * View: over [GLIDE_NANOS], from where the edge shows now. Android runs no
 * animation on its compositor by itself, so the glide asks for a Choreographer
 * frame callback only at the time the edge reaches the next device pixel, and
 * [move] sets the View's `translationX` or `scaleX` there; it asks for none
 * once the edge arrives. A value during a glide starts its glide from where
 * the last one has got to.
 */
class PixelGlide(
    private val move: (Float) -> Unit,
    /** The clock frame times are on: Choreographer's, `System.nanoTime`. */
    private val now: () -> Long = System::nanoTime,
) : Choreographer.FrameCallback {
    /** Where the edge shows now, in pixels. */
    var shown = 0f
        private set

    private var from = 0f
    private var to = 0f
    private var startNanos = 0L
    private var gliding = false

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
        from = shown
        to = target
        startNanos = now()
        gliding = true
        postNextPixel(startNanos)
    }

    /** End the glide where it has got to, asking for no more frames. */
    fun stop() {
        if (gliding) Choreographer.getInstance().removeFrameCallback(this)
        gliding = false
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!gliding) return
        val elapsed = frameTimeNanos - startNanos
        if (elapsed >= GLIDE_NANOS) {
            gliding = false
            show(to)
            return
        }
        show(from + (to - from) * elapsed / GLIDE_NANOS)
        postNextPixel(frameTimeNanos)
    }

    /** Ask for the frame at which the edge reaches its next whole pixel toward [to], or [to] itself. */
    private fun postNextPixel(nowNanos: Long) {
        val next = if (to > from) minOf(floor(shown) + 1f, to) else maxOf(ceil(shown) - 1f, to)
        val reachNanos = startNanos + ((next - from) / (to - from) * GLIDE_NANOS).toLong()
        val delayMillis = ((reachNanos - nowNanos + NANOS_PER_MILLI - 1) / NANOS_PER_MILLI).coerceAtLeast(0L)
        Choreographer.getInstance().postFrameCallbackDelayed(this, delayMillis)
    }

    private fun show(edge: Float) {
        shown = edge
        move(edge)
    }
}
