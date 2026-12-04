package fm.bae.app.ui.components

import android.animation.ObjectAnimator
import android.animation.TimeInterpolator
import android.content.Context
import android.graphics.Outline
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.view.ViewOutlineProvider
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.FrameLayout
import android.widget.ProgressBar
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.observeAndroidAnimatorScale
import fm.bae.fastvalues.FrameFollowing
import fm.bae.fastvalues.LatestSource

/** How tall a bar's track is. */
private const val BAR_HEIGHT_DP = 4f

/** The range that the bar reports to a screen reader. */
private const val PERCENT = 100f

/** The gap between the filled part and the rest of the track: Material 3's own. */
private const val GAP_DP = 4f

/** How long the moving bar's piece takes to cross the track at the normal animator scale. */
private const val CROSSING_MILLIS = 1_500L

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
 * A new fraction moves two of them with `translationX`, and the moving piece is one `translationX`
 * animation, so no frame draws the bar again or lays it out.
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
    private val crossing = Crossing(context)
    private val piece = part()
    private val before = part()
    private val after = part()

    private val following =
        FrameFollowing<Double>(this) { share ->
            if (share == null) clearProgress() else showFraction(share.toFloat())
        }
    private var shownInWindow = false
    private var showing = Showing.NOTHING
    private var fraction = 0f
    private var stopObservingScale: (() -> Unit)? = null
    private var animator: ObjectAnimator? = null
    private var animatorScale = 0f

    private enum class Showing { NOTHING, COUNTED, MOVING }

    init {
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
        clipChildren = true
        clipToOutline = true
        outlineProvider =
            object : ViewOutlineProvider() {
                override fun getOutline(
                    view: View,
                    outline: Outline,
                ) = outline.setRoundRect(0, 0, view.width, view.height, view.height / 2f)
            }
        crossing.addView(before)
        crossing.addView(piece)
        crossing.addView(after)
        addView(rest)
        addView(filled)
        addView(crossing)
        addView(stop)
        for (child in listOf(rest, filled, crossing, stop)) child.visibility = INVISIBLE
    }

    /** Where the filled part's right end is, in pixels from the track's start. */
    internal val filledEdge: Float get() = filled.translationX + width

    /** Where the rest of the track starts, in pixels from the track's start. */
    internal val restEdge: Float get() = rest.translationX

    /** Where the moving piece's group stands: the piece's start, in pixels from the track's start. */
    internal val crossingOffset: Float get() = crossing.translationX

    /** Whether the moving piece is crossing. */
    internal val isCrossing: Boolean get() = animator != null

    /** Reports the bar to a screen reader as a progress bar of a percent. */
    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = ProgressBar::class.java.name
        if (showing == Showing.COUNTED) {
            info.rangeInfo =
                AccessibilityNodeInfo.RangeInfo.obtain(
                    AccessibilityNodeInfo.RangeInfo.RANGE_TYPE_PERCENT,
                    0f,
                    PERCENT,
                    fraction * PERCENT,
                )
        }
    }

    fun applyAccent(accent: Color) {
        val fillColor = accent.toArgb()
        val trackColor = accent.copy(alpha = ThemeOpacity.tintStrong).toArgb()
        for (view in listOf(filled, piece, stop)) (view.background as GradientDrawable).setColor(fillColor)
        for (view in listOf(rest, before, after)) (view.background as GradientDrawable).setColor(trackColor)
    }

    /** Shows the latest value [share] holds, read each display frame while core sends new ones. */
    fun follow(share: LatestSource<Double>) = following.follow(share)

    fun stopFollowing() = following.stop()

    /** Shows [share] of the track filled. */
    fun showFraction(share: Float) {
        if (showing == Showing.COUNTED && fraction == share) return
        show(Showing.COUNTED)
        fraction = share
        placeCounted()
    }

    /** Hides the bar while the byte measurement it needs is absent. */
    fun clearProgress() {
        show(Showing.NOTHING)
    }

    /** Shows a piece crossing the track, while a step counts nothing. */
    fun showMoving() {
        if (showing == Showing.MOVING) return
        show(Showing.MOVING)
        placeCrossing()
        if (shownInWindow) observeCrossing()
    }

    /** Swaps what the bar shows, which changes only when the kind of progress does. */
    private fun show(next: Showing) {
        if (showing == next) return
        stopCrossing()
        showing = next
        importantForAccessibility =
            if (next == Showing.NOTHING) IMPORTANT_FOR_ACCESSIBILITY_NO else IMPORTANT_FOR_ACCESSIBILITY_YES
        val counted = if (next == Showing.COUNTED) VISIBLE else INVISIBLE
        rest.visibility = counted
        filled.visibility = counted
        crossing.visibility = if (next == Showing.MOVING) VISIBLE else INVISIBLE
        stop.visibility = if (next == Showing.NOTHING) INVISIBLE else VISIBLE
    }

    override fun onVisibilityAggregated(isVisible: Boolean) {
        super.onVisibilityAggregated(isVisible)
        if (shownInWindow == isVisible) return
        shownInWindow = isVisible
        if (showing != Showing.MOVING) return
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
        animator?.cancel()
        animator = null
        if (showing != Showing.MOVING) return
        placeCrossing()
        if (animatorScale <= 0f || width == 0) return
        animator =
            ObjectAnimator.ofFloat(crossing, TRANSLATION_X, pieceStart(0f), pieceStart(1f)).apply {
                duration = CROSSING_MILLIS
                interpolator = TimeInterpolator { it }
                repeatCount = ObjectAnimator.INFINITE
                start()
                setCurrentFraction(MOVING_REST_PHASE)
            }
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
        crossing.layout(0, 0, pieceWidth, height)
        piece.layout(0, 0, pieceWidth, height)
        before.layout(-barWidth - gap.toInt(), 0, -gap.toInt(), height)
        after.layout(pieceWidth + gap.toInt(), 0, pieceWidth + gap.toInt() + barWidth, height)
        if (changed) {
            placeCounted()
            restartCrossing()
        }
    }

    /** The filled part's right end at the fraction, and the rest of the track a gap after it. */
    private fun placeCounted() {
        val end = width * fraction
        filled.translationX = end - width
        rest.translationX = if (fraction > 0f) end + gap else 0f
    }

    private fun placeCrossing() {
        crossing.translationX = pieceStart(MOVING_REST_PHASE)
    }

    /** Where the piece's start is once it has crossed [phase] of its way, from before the track to past it. */
    private fun pieceStart(phase: Float): Float {
        val piece = width * MOVING_SHARE
        return -piece + (width + piece) * phase
    }

    /** The parts that cross together; the bar lays out their children, which reach past the group's own edges. */
    private class Crossing(
        context: Context,
    ) : ViewGroup(context) {
        init {
            clipChildren = false
        }

        override fun onLayout(
            changed: Boolean,
            l: Int,
            t: Int,
            r: Int,
            b: Int,
        ) = Unit
    }

    private fun part(shape: Int = GradientDrawable.RECTANGLE): View =
        View(context).apply {
            importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
            background =
                GradientDrawable().apply {
                    this.shape = shape
                    if (shape == GradientDrawable.RECTANGLE) cornerRadius = dp(BAR_HEIGHT_DP) / 2f
                }
            layoutParams = ViewGroup.LayoutParams(0, 0)
        }

    private fun dp(value: Float): Float {
        val metrics = resources.displayMetrics
        return TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, metrics)
    }
}
