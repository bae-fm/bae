package fm.bae.app.ui.components

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Rect
import android.graphics.drawable.AnimatedVectorDrawable
import android.graphics.drawable.Drawable
import android.os.Build
import android.os.SystemClock
import android.view.View
import androidx.annotation.DrawableRes
import fm.bae.app.BugReports
import fm.bae.app.ui.appearance.observeAndroidAnimatorScale
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import kotlin.math.roundToInt

/**
 * How long the view waits before it reads again whether the process's animations are on, while they lag the setting
 * on Android 12L and earlier, which tells an app of no change to them.
 */
private const val SCALE_RECHECK_MS = 100L

/** How long the view waits for the process's animations to come on, as the setting says, before it gives up. */
private const val SCALE_WAIT_MS = 2_000L

/**
 * A drawing that loops as an [AnimatedVectorDrawable] ([loop]), which Android's render thread plays: the app runs
 * nothing on each frame while it loops. It loops while it is in a window and shown and while the
 * system's animator scale is above zero, at the speed that scale sets; otherwise it rests at the drawing's own pose.
 *
 * The view draws one copy of the drawing for each of its [Layer]s, in order. With [fill] each copy fills the view;
 * otherwise each keeps the drawing's shape, as large as fits, in the view's middle. [bugs] takes the bug it finds.
 *
 * The render thread plays a drawing only when a view's own render node draws it, so the drawing is in a view, never
 * in a Compose layer.
 */
open class LoopingVectorView(
    context: Context,
    @param:DrawableRes private val loop: Int,
    private val bugs: BugReports,
    private val fill: Boolean = false,
) : View(context) {
    /** One copy of the drawing: [tint] in place of its own colours when given, moved by [dx] and [dy] pixels. */
    data class Layer(
        val tint: Int? = null,
        val dx: Float = 0f,
        val dy: Float = 0f,
    )

    private var layers = listOf(Layer())
    private var drawables = layers.map(::drawable)
    private var shown = false
    private var stopObserving: (() -> Unit)? = null
    private var scale = 0f
    private var still = false
    private val recheck = Runnable { start() }

    /** When the view began waiting for the process's animator scale, on the uptime clock, or null when it waits not. */
    private var waitingSince: Long? = null
    private val bounds = Rect()

    /** Whether the drawing loops now: its animations started on the render thread, and not yet put back at rest. */
    var isLooping = false
        private set

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    /** Draws a copy of the drawing for each of [next], starting the loop again on new copies. */
    fun setLayers(next: List<Layer>) {
        if (layers == next) return
        layers = next
        restart()
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        shown = isVisible
        watch()
    }

    override fun onDetachedFromWindow() {
        shown = false
        watch()
        super.onDetachedFromWindow()
    }

    /** Watches the animator scale while the drawing is shown, and puts it at rest when it is not. */
    private fun watch() {
        if (shown && stopObserving == null) {
            stopObserving = observeAndroidAnimatorScale(context, ::onScale)
        } else if (!shown && stopObserving != null) {
            stopObserving?.invoke()
            stopObserving = null
            onScale(0f)
        }
        tellStill()
    }

    private fun onScale(next: Float) {
        if (scale == next) return
        scale = next
        restart()
        tellStill()
    }

    private fun tellStill() {
        val next = shown && scale == 0f
        if (still == next) return
        still = next
        onStill(next)
    }

    /**
     * Hears each change of whether the view is shown while the system's animations are off ([still]), when the
     * drawing rests, for a drawing that moves some other way then.
     */
    protected open fun onStill(still: Boolean) = Unit

    /**
     * Puts new copies of the drawing in place, at rest, and starts them when the scale is above zero. A drawing reads
     * the process's animator scale once, as it starts, so a new scale needs new copies. On Android 12L and earlier
     * the setting and Battery Saver can change before WindowManager gives this process the new scale, and nothing
     * tells the app when it does, so the view reads again whether the process's animations are on until that agrees
     * with the setting, for at most [SCALE_WAIT_MS].
     */
    private fun restart() {
        removeCallbacks(recheck)
        waitingSince = null
        for (drawable in drawables) {
            drawable.callback = null
            if (isLooping) drawable.reset()
        }
        drawables = layers.map(::drawable)
        placeDrawables()
        isLooping = false
        if (scale > 0f) start()
        invalidate()
    }

    /**
     * Starts the copies, which the view does only while the scale it heard of is above zero. Android 13 and later
     * tell the view the process's own scale. Earlier versions tell the app only whether the process's animations are
     * on ([ValueAnimator.areAnimatorsEnabled]), so there the view waits until they are, and a change between two
     * speeds above zero starts the copies at the speed the process has then. When the process's animations are still
     * off after [SCALE_WAIT_MS], the view reports it as a bug and rests.
     */
    private fun start() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU && !ValueAnimator.areAnimatorsEnabled()) {
            val now = SystemClock.uptimeMillis()
            val since = waitingSince ?: now.also { waitingSince = it }
            if (now - since < SCALE_WAIT_MS) {
                postDelayed(recheck, SCALE_RECHECK_MS)
                return
            }
            // The loop shows the outcome where it is, at rest, so no snackbar.
            bugs.reportShownInPlace(
                "a looping drawing's wait for the animator scale",
                IllegalStateException(
                    "the process's animations are still off after ${SCALE_WAIT_MS}ms, " +
                        "while the setting's scale is $scale",
                ),
            )
            return
        }
        waitingSince = null
        isLooping = true
        for (drawable in drawables) drawable.start()
    }

    private fun drawable(layer: Layer): AnimatedVectorDrawable {
        val drawable = checkNotNull(context.getDrawable(loop)).mutate() as AnimatedVectorDrawable
        layer.tint?.let(drawable::setTint)
        drawable.callback = this
        return drawable
    }

    override fun verifyDrawable(who: Drawable): Boolean = who in drawables || super.verifyDrawable(who)

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) {
        countsViewMeasure(this)
        super.onMeasure(widthMeasureSpec, heightMeasureSpec)
    }

    override fun onLayout(
        changed: Boolean,
        left: Int,
        top: Int,
        right: Int,
        bottom: Int,
    ) {
        countsViewLayout(this)
        super.onLayout(changed, left, top, right, bottom)
    }

    override fun onSizeChanged(
        w: Int,
        h: Int,
        oldw: Int,
        oldh: Int,
    ) {
        super.onSizeChanged(w, h, oldw, oldh)
        placeDrawables()
    }

    /** Each copy's bounds: the whole view with [fill], else the drawing's shape fitted to the view's middle. */
    private fun placeDrawables() {
        val first = drawables.firstOrNull() ?: return
        if (fill) {
            bounds.set(0, 0, width, height)
        } else {
            check(first.intrinsicWidth > 0 && first.intrinsicHeight > 0) {
                "the looping drawing has no size of its own"
            }
            val fit = minOf(width.toFloat() / first.intrinsicWidth, height.toFloat() / first.intrinsicHeight)
            val drawnWidth = (first.intrinsicWidth * fit).roundToInt()
            val drawnHeight = (first.intrinsicHeight * fit).roundToInt()
            val left = (width - drawnWidth) / 2
            val top = (height - drawnHeight) / 2
            bounds.set(left, top, left + drawnWidth, top + drawnHeight)
        }
        for (drawable in drawables) drawable.bounds = bounds
    }

    override fun onDraw(canvas: Canvas) {
        for ((layer, drawable) in layers.zip(drawables)) {
            if (layer.dx == 0f && layer.dy == 0f) {
                drawable.draw(canvas)
            } else {
                val saved = canvas.save()
                canvas.translate(layer.dx, layer.dy)
                drawable.draw(canvas)
                canvas.restoreToCount(saved)
            }
        }
    }
}
