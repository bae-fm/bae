package fm.bae.app.ui.components

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Rect
import android.view.View
import android.widget.FrameLayout
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import fm.bae.app.BugReports
import fm.bae.app.R
import fm.bae.app.ui.appearance.observeAndroidAnimatorScale
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.PixelGlide
import fm.bae.fastvalues.ValueFollowing
import kotlin.math.PI

/** The box of the ring's measures, which scale with the view. */
private const val BOX = 16f

/** The radius down the middle of the stroke, in the box. */
private const val RADIUS = 6.25f

/** The stroke's width, in the box. */
private const val STROKE = 1.75f

/** Degrees in a whole circle and in half of one, and where the top and the bottom are on a canvas. */
private const val WHOLE = 360f
private const val HALF = 180f
private const val TOP = -90f
private const val BOTTOM = 90f

/** With the system's animations off, the arc turns a step this often, a whole turn in [STEPS] steps. */
private const val STEP_MILLIS = 300L
private const val STEPS = 8

/** What a progress ring shows. */
sealed interface RingShare {
    /**
     * The share that [source], core's stream, hands the ring, which the ring glides to. While the stream holds none,
     * as before it names the key or after a failed read, the arc turns when [turnsWithoutShare], and the ring is
     * empty otherwise.
     */
    data class Followed(
        val source: LatestSource<Double>,
        val turnsWithoutShare: Boolean,
    ) : RingShare

    /** The share the ring's composable gives it, which shows at once. */
    data class Fixed(
        val share: Double,
    ) : RingShare

    /** No share: the arc turns. */
    data object Turning : RingShare
}

/**
 * The progress ring: a hairline track and, over it, an accent stroke with round ends that fills clockwise from the top
 * as far as a share, or an arc of a quarter that turns. The stroke is two half rings and a dot at each end, each drawn
 * once in a view of its own: a new share turns them with `rotation`, a half ring into the half of the box that clips
 * it, so no frame draws the ring again. A stream's new share glides the stroke's end, which turns the views only when
 * the end reaches a new pixel. Android's render thread turns the arc, and with the system's animations off the arc
 * advances in eight steps over 2.4 seconds. It is decoration to a screen reader: the view it is in names what it stands
 * for. [bugs] takes the bugs the turn finds.
 */
class AndroidProgressRingView(
    context: Context,
    bugs: BugReports,
) : FrameLayout(context) {
    private val track = RingPart(context, RingShape.CIRCLE)

    /** The stroke's first half, which turns into the right half from the left one. */
    private val first = RingPart(context, RingShape.LEFT_HALF)

    /** The stroke's second half, which turns into the left half from the right one. */
    private val second = RingPart(context, RingShape.RIGHT_HALF)
    private val rightHalf = FrameLayout(context).apply { addView(first) }
    private val leftHalf = FrameLayout(context).apply { addView(second) }
    private val startCap = RingPart(context, RingShape.TOP_DOT)
    private val endCap = RingPart(context, RingShape.TOP_DOT)
    private val turning = LoopingVectorView(context, R.drawable.progress_ring_turning, bugs)

    private val following = ValueFollowing<Double> { share, arrival -> draw(share, arrival) }

    /** The stroke's end, in pixels along the circle from the top, which a pushed share glides. */
    private val end = PixelGlide(::placeEnd)

    /** The share the stroke shows; null while the ring is empty or turns. */
    var share: Double? = null
        private set
    private var turnsWithoutShare = false
    private var turns = false
    private var shown = false
    private var stopObserving: (() -> Unit)? = null
    private val step =
        object : Runnable {
            override fun run() {
                turning.rotation = (turning.rotation + WHOLE / STEPS) % WHOLE
                postDelayed(this, STEP_MILLIS)
            }
        }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        turning.visibility = GONE
        for (child in listOf(track, rightHalf, leftHalf, startCap, endCap, turning)) addView(child)
        placeEnd(0f)
    }

    fun applyColors(
        accent: Color,
        hairline: Color,
    ) {
        for (part in listOf(first, second, startCap, endCap)) part.setColor(accent.toArgb())
        track.setColor(hairline.toArgb())
        turning.setLayers(listOf(LoopingVectorView.Layer(tint = accent.toArgb())))
    }

    /** Shows [content], following its stream when it has one. */
    fun show(content: RingShare) {
        when (content) {
            is RingShare.Followed -> {
                val changed = turnsWithoutShare != content.turnsWithoutShare
                turnsWithoutShare = content.turnsWithoutShare
                if (following.follows(content.source)) {
                    if (changed) draw(share, FastValueArrival.CURRENT)
                } else {
                    following.follow(content.source)
                }
            }

            is RingShare.Fixed -> {
                following.stop()
                turnsWithoutShare = false
                draw(content.share, FastValueArrival.CURRENT)
            }

            RingShare.Turning -> {
                following.stop()
                turnsWithoutShare = true
                draw(null, FastValueArrival.CURRENT)
            }
        }
    }

    /** Shows a step's [share], which the ring glides to as [arrival] says; null turns the arc. */
    fun showStep(
        share: Double?,
        arrival: FastValueArrival,
    ) {
        following.stop()
        turnsWithoutShare = true
        draw(share, arrival)
    }

    fun stopFollowing() = following.stop()

    /** Whether the arc is out in place of the stroke. */
    val isTurning: Boolean get() = turns

    private fun draw(
        next: Double?,
        arrival: FastValueArrival,
    ) {
        val drawn = share
        share = next?.coerceIn(0.0, 1.0)
        turns = next == null && turnsWithoutShare
        turning.visibility = if (turns) VISIBLE else GONE
        end.moveTo(length(share), arrival.glide(drawn, share ?: 0.0))
        watch()
    }

    /** Turns the stroke's parts so that it ends [end] pixels along the circle; an empty stroke shows none of them. */
    private fun placeEnd(end: Float) {
        val length = length(1.0)
        val sweep = if (length > 0f) end / length * WHOLE else 0f
        first.rotation = sweep.coerceAtMost(HALF)
        second.rotation = (sweep - HALF).coerceAtLeast(0f)
        endCap.rotation = sweep
        // A round end draws a dot for a stroke of no length, and a half ring's edge shows where its clip cuts it.
        val drawn = if (sweep > 0f) 1f else 0f
        for (part in listOf(first, startCap, endCap)) part.alpha = drawn
        second.alpha = if (sweep > HALF) 1f else 0f
    }

    override fun onSizeChanged(
        width: Int,
        height: Int,
        oldWidth: Int,
        oldHeight: Int,
    ) {
        super.onSizeChanged(width, height, oldWidth, oldHeight)
        rightHalf.clipBounds = Rect(width / 2, 0, width, height)
        leftHalf.clipBounds = Rect(0, 0, width / 2, height)
    }

    /** How far along the circle a stroke of [share] ends, in pixels. */
    private fun length(share: Double?): Float = (2 * PI * RADIUS * scale() * (share ?: 0.0)).toFloat()

    /** Pixels to a unit of the box. */
    private fun scale(): Float = minOf(width, height) / BOX

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        shown = isVisible
        watch()
    }

    override fun onDetachedFromWindow() {
        shown = false
        watch()
        end.stop()
        super.onDetachedFromWindow()
    }

    /** Watches the animator scale while the arc is out and shown, and steps it while the scale is zero. */
    private fun watch() {
        val wanted = shown && turns
        if (wanted && stopObserving == null) {
            stopObserving = observeAndroidAnimatorScale(context, ::onScale)
        } else if (!wanted && stopObserving != null) {
            stopObserving?.invoke()
            stopObserving = null
            removeCallbacks(step)
            turning.rotation = 0f
        }
    }

    private fun onScale(scale: Float) {
        removeCallbacks(step)
        if (scale > 0f) {
            turning.rotation = 0f
        } else {
            postDelayed(step, STEP_MILLIS)
        }
    }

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
        if (changed) end.moveTo(length(share), FastValueArrival.CURRENT)
    }
}

/** The parts the ring is made of, each as large as the ring. */
private enum class RingShape {
    CIRCLE,
    LEFT_HALF,
    RIGHT_HALF,

    /** The round end of a stroke, at the top. */
    TOP_DOT,
}

/** One part of the ring, which draws its [shape] once, and again only as its colour or size changes. */
private class RingPart(
    context: Context,
    private val shape: RingShape,
) : View(context) {
    private val paint =
        Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = if (shape == RingShape.TOP_DOT) Paint.Style.FILL else Paint.Style.STROKE
        }

    fun setColor(color: Int) {
        if (paint.color == color) return
        paint.color = color
        invalidate()
    }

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

    override fun onDraw(canvas: Canvas) {
        val scale = minOf(width, height) / BOX
        val radius = RADIUS * scale
        val x = width / 2f
        val y = height / 2f
        paint.strokeWidth = STROKE * scale

        fun arc(
            start: Float,
            sweep: Float,
        ) = canvas.drawArc(x - radius, y - radius, x + radius, y + radius, start, sweep, false, paint)
        when (shape) {
            RingShape.CIRCLE -> canvas.drawCircle(x, y, radius, paint)
            RingShape.LEFT_HALF -> arc(BOTTOM, HALF)
            RingShape.RIGHT_HALF -> arc(TOP, HALF)
            RingShape.TOP_DOT -> canvas.drawCircle(x, y - radius, STROKE * scale / 2f, paint)
        }
    }
}
