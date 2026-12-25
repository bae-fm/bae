package fm.bae.app.ui.playback

import android.os.SystemClock
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup

/** A touch of [action] on this line, [fraction] of the way along its track from the left. */
internal fun SeekLineView.touch(
    action: Int,
    fraction: Double,
) {
    val x = paddingLeft + fraction * lineWidth
    val now = SystemClock.uptimeMillis()
    val event = MotionEvent.obtain(now, now, action, x.toFloat(), height / 2f, 0)
    dispatchTouchEvent(event)
    event.recycle()
}

/** The one view of type [V] among [below] and the views it contains. */
internal inline fun <reified V : View> only(below: View): V =
    checkNotNull(views(below).filterIsInstance<V>().singleOrNull()) { "one ${V::class.simpleName} shows" }

internal fun views(below: View): Sequence<View> =
    sequence {
        yield(below)
        if (below is ViewGroup) {
            for (index in 0 until below.childCount) yieldAll(views(below.getChildAt(index)))
        }
    }
