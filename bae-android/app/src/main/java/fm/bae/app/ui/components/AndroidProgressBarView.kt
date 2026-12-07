package fm.bae.app.ui.components

import android.content.Context
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.Choreographer
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.FrameLayout
import android.widget.ProgressBar
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.observeAndroidAnimatorScale
import fm.bae.fastvalues.FastValueArrival
import fm.bae.fastvalues.LatestSource
import fm.bae.fastvalues.PixelGlide
import fm.bae.fastvalues.ValueFollowing

/** How tall a bar's track is. */
private const val BAR_HEIGHT_DP = 4f

/** The range that the bar reports to a screen reader. */
private const val PERCENT = 100f

/** The gap between the filled part and the rest of the track: Material 3's own. */
private const val GAP_DP = 4f

/** How long the moving bar's piece takes to cross the track at the normal animator scale, in nanoseconds. */
private const val CROSSING_NANOS = 1_500_000_000.0

/** The moving bar's piece, as a share of the track's width. */
private const val MOVING_SHARE = 0.3f

/** Where the piece's start rests, as a share of the track's width, before the bar first moves and in a still frame. */
private const val MOVING_REST_START = 0.38f

/** [MOVING_REST_START] as the phase that puts the piece's start there: the piece spans [MOVING_SHARE] of the track. */
private const val MOVING_REST_PHASE = (MOVING_REST_START + MOVING_SHARE) / (1f + MOVING_SHARE)

/**
 * Material 3's linear progress bar: 4 dp tall with rounded ends, the filled part, a gap, the rest of
 * the track and a dot at its end that marks where the bar stops. The bar shows the fraction that
 * callers pass to [showFraction], or follows a stream's value after [follow]. [showMoving] swaps the
 * fraction for a piece that crosses the track again and again, for a step that counts nothing.
 *
 * Each part is a full-width rounded view inside the track, which clips them to its rounded ends.
 * A new fraction moves two of them with `translationX`, a pushed one in a glide that moves them
 * only at each new pixel, and the moving piece is one `translationX` animation, so no frame draws
 * the bar again or lays it out.
 */
internal class AndroidProgressBarView(
    context: Context,
) : FrameLayout(context) {
    private val gap = dp(GAP_DP)
    private val height = dp(BAR_HEIGHT_DP).toInt()

    private val filled = part()
    private val rest = part()
    private val stop = part(shape = GradientDrawable.OVAL)

    /** What moves in [showMoving]: the piece and the track either side of it, which cross together. */
    private val crossing = LayoutlessGroup(context)
    private val piece = part()
    private val before = part()
    private val after = part()

    private val following =
        ValueFollowing<Double> { share, arrival ->
            if (share == null) clearProgress() else showFraction(share.toFloat(), arrival)
        }

    /** The filled part's end, in pixels from the track's start, which a pushed fraction glides. */
    private val end = PixelGlide(::placeEnd)
    private var shownInWindow = false
    private var showing: Showing = Showing.Nothing
    private val counted = Showing.Counted()
    private var stopObservingScale: (() -> Unit)? = null
    private var crossingStart: Long? = null
    private val display = Choreographer.getInstance()
    private val frame = Choreographer.FrameCallback(::advance)
    private var animatorScale = 0f

    private sealed interface Showing {
        data object Nothing : Showing

        /** The fraction filled, which one instance keeps so that a new value allocates nothing. */
        class Counted : Showing {
            var fraction = 0f
        }

        data object Moving : Showing
    }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
        clipChildren = true
        clipToOutline = true
        outlineProvider = PillOutline
        crossing.addView(before)
        crossing.addView(piece)
        crossing.addView(after)
        addView(rest)
        addView(filled)
        addView(crossing)
        addView(stop)
        for (child in listOf(rest, filled, crossing, stop)) child.visibility = INVISIBLE
    }

    /** Where the moving piece's group stands: the piece's start, in pixels from the track's start. */
    internal val crossingOffset: Float get() = crossing.translationX

    /** Reports the bar to a screen reader as a progress bar of a percent. */
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = ProgressBar::class.java.name
        if (showing === counted) {
            info.rangeInfo =
                AccessibilityNodeInfo.RangeInfo.obtain(
                    AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_PERCENT,
                    0f,
                    PERCENT,
                    counted.fraction * PERCENT,
                )
        }
    }

    fun applyAccent(accent: Color) {
        val fillColor = accent.toArgb()
        val trackColor = accent.copy(alpha = ThemeOpacity.tintStrong).toArgb()
        for (view in listOf(filled, piece, stop)) view.setPartColor(fillColor)
        for (view in listOf(rest, before, after)) view.setPartColor(trackColor)
    }

    /** Shows each value [share] holds, gliding to each new one core sends. */
    fun follow(share: LatestSource<Double>) = following.follow(share)

    fun stopFollowing() = following.stop()

    /**
     * Shows [share] of the track filled: a pushed share glides the filled part's end there from where it
     * is, while the bar shows a share already; any other shows at once.
     */
    fun showFraction(
        share: Float,
        arrival: FastValueArrival = FastValueArrival.CURRENT,
    ) {
        if (showing === counted && counted.fraction == share) return
        val glides = showing === counted && counted.fraction > 0f && share > 0f
        show(counted)
        counted.fraction = share
        end.moveTo(width * share, if (glides) arrival.toward(share.toDouble()) else FastValueArrival.CURRENT)
    }

    /** Hides the bar while the byte measurement it needs is absent. */
    fun clearProgress() {
        show(Showing.Nothing)
    }

    /** Shows a piece crossing the track, while a step counts nothing. */
    fun showMoving() {
        if (showing == Showing.Moving) return
        show(Showing.Moving)
        placeCrossing()
        if (isAttachedToWindow && isShown) observeCrossing()
    }

    /** Swaps what the bar shows, which changes only when the kind of progress does. */
    private fun show(next: Showing) {
        if (showing == next) return
        end.stop()
        stopCrossing()
        showing = next
        importantForAccessibility =
            if (next == Showing.Nothing) IMPORTANT_FOR_ACCESSIBILITY_NO else IMPORTANT_FOR_ACCESSIBILITY_YES
        val counted = if (next === counted) VISIBLE else INVISIBLE
        rest.visibility = counted
        filled.visibility = counted
        crossing.visibility = if (next == Showing.Moving) VISIBLE else INVISIBLE
        stop.visibility = if (next == Showing.Nothing) INVISIBLE else VISIBLE
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        if (shownInWindow == isVisible) return
        shownInWindow = isVisible
        if (showing != Showing.Moving) return
        if (isVisible) observeCrossing() else stopCrossing()
    }

    override fun onDetachedFromWindow() {
        shownInWindow = false
        stopCrossing()
        super.onDetachedFromWindow()
    }

    private fun observeCrossing() {
        if (stopObservingScale != null) return
        stopObservingScale = observeAndroidAnimatorScale(context, ::cross)
    }

    /** Ends the crossing and the watch on the animator scale that starts it. */
    private fun stopCrossing() {
        stopObservingScale?.invoke()
        stopObservingScale = null
        cross(0f)
    }

    /** Runs the crossing while the animator [scale] is above zero, and rests the piece at its still place otherwise. */
    private fun cross(scale: Float) {
        if (animatorScale == scale) return
        animatorScale = scale
        restartCrossing()
    }

    private fun restartCrossing() {
        display.removeFrameCallback(frame)
        crossingStart = null
        if (showing != Showing.Moving) return
        placeCrossing()
        if (animatorScale <= 0f || width == 0) return
        display.postFrameCallback(frame)
    }

    /** Moves the piece along its crossing to where [time] puts it: only a render node property changes. */
    private fun advance(time: Long) {
        val start = crossingStart ?: time.also { crossingStart = it }
        val crossings = (time - start) / (CROSSING_NANOS * animatorScale)
        crossing.translationX = pieceStart(((MOVING_REST_PHASE + crossings) % 1.0).toFloat())
        display.postFrameCallback(frame)
    }

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) = setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), height)

    override fun onLayout(
        changed: Boolean,
        left: Int,
        top: Int,
        right: Int,
        bottom: Int,
    ) {
        val barWidth = right - left
        rest.layout(0, 0, barWidth, height)
        filled.layout(0, 0, barWidth, height)
        stop.layout(barWidth - height, 0, barWidth, height)
        val pieceWidth = (barWidth * MOVING_SHARE).toInt()
        // The group spans the piece and the track either side of it, so that its own clip cuts none of them.
        val gapWidth = gap.toInt()
        val beforeWidth = barWidth + gapWidth
        crossing.layout(-beforeWidth, 0, pieceWidth + beforeWidth, height)
        before.layout(0, 0, barWidth, height)
        piece.layout(beforeWidth, 0, beforeWidth + pieceWidth, height)
        after.layout(beforeWidth + pieceWidth + gapWidth, 0, beforeWidth + pieceWidth + gapWidth + barWidth, height)
        if (changed) {
            placeCounted()
            restartCrossing()
        }
    }

    /** The filled part's right end at the fraction, at once, and the rest of the track a gap after it. */
    private fun placeCounted() {
        if (showing !== counted) return
        end.moveTo(width * counted.fraction, FastValueArrival.CURRENT)
    }

    /** The filled part's right end [end] pixels along the track, and the rest of the track a gap after it. */
    private fun placeEnd(end: Float) {
        filled.translationX = end - width
        rest.translationX = if (end > 0f) end + gap else 0f
    }

    private fun placeCrossing() {
        crossing.translationX = pieceStart(MOVING_REST_PHASE)
    }

    /** Where the piece's start is once it has crossed [phase] of its way, from before the track to past it. */
    private fun pieceStart(phase: Float): Float {
        val piece = width * MOVING_SHARE
        return -piece + (width + piece) * phase
    }

    private fun part(shape: Int = GradientDrawable.RECTANGLE): View =
        colorPart(context, shape).apply {
            if (shape == GradientDrawable.RECTANGLE) {
                (background as GradientDrawable).cornerRadius = dp(BAR_HEIGHT_DP) / 2f
            }
        }

    private fun dp(value: Float): Float {
        val metrics = resources.displayMetrics
        return TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, metrics)
    }
}
