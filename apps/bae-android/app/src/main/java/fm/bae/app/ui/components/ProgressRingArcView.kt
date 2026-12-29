package fm.bae.app.ui.components

import android.content.Context
import fm.bae.app.BugReports
import fm.bae.app.R

/** With the system's animations off, the arc turns a step this often, a whole turn in [STEPS] steps. */
private const val STEP_MILLIS = 300L
private const val STEPS = 8
private const val WHOLE = 360f

/**
 * The progress ring's turning arc: a quarter of the circle, which Android's render thread turns once in 800ms at an
 * animator scale of one. While the system's animations are off the drawing rests, and the view turns itself instead,
 * in eight steps over 2.4 seconds, for as long as it is shown, which it is not while its activity is stopped.
 * [bugs] takes the bugs the turn finds.
 */
class ProgressRingArcView(
    context: Context,
    bugs: BugReports,
) : LoopingVectorView(context, R.drawable.progress_ring_turning, bugs) {
    private val step =
        object : Runnable {
            override fun run() {
                rotation = (rotation + WHOLE / STEPS) % WHOLE
                postDelayed(this, STEP_MILLIS)
            }
        }

    override fun onStill(still: Boolean) {
        removeCallbacks(step)
        rotation = 0f
        if (still) postDelayed(step, STEP_MILLIS)
    }
}
