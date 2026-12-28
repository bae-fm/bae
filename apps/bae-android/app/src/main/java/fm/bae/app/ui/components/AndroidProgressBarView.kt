package fm.bae.app.ui.components

import android.content.Context
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
import android.widget.FrameLayout
import android.widget.ProgressBar
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import fm.bae.app.BugReports
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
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

/**
 * Material 3's linear progress bar: 4 dp tall with rounded ends, the filled part, a gap, the rest of
 * the track and a dot at its end that marks where the bar stops. The bar shows the fraction that
 * callers pass to [showFraction], or follows a stream's value after [follow]. [showMoving] swaps the
 * fraction for a piece that crosses the track again and again, for a step that counts nothing.
 *
 * The filled part, the rest of the track and the stop dot are full-width rounded views inside the track, which clips
 * them to its rounded ends. A new fraction moves two of them with `translationX`, a pushed one in a glide that moves
 * them only at each new pixel, so no frame draws the bar again or lays it out. The moving piece and the track either
 * side of it are one animated vector ([crossing]), which Android's render thread plays, so the app runs nothing on
 * each frame while the piece crosses. [bugs] takes the bugs the crossing finds.
 */
class AndroidProgressBarView(
    context: Context,
    bugs: BugReports,
) : FrameLayout(context) {
    private val gap = dp(GAP_DP)
    private val height = dp(BAR_HEIGHT_DP).toInt()

    private val filled = part()
    private val rest = part()
    private val stop = part(shape = GradientDrawable.OVAL)

    /**
     * What moves in [showMoving]: the piece and the track either side of it, which cross together. It loops while it is
     * shown, and rests at its still place while it is not or while the system's animator scale is 0.
     *
     * The drawing is 320dp wide and stretches to the bar's width, so the gaps and the rounded ends between the piece
     * and the track stretch or shrink a little with it, away from their 4dp. This is known: the bar draws the crossing
     * this way to see how it looks, and may keep it.
     */
    private val crossing = LoopingVectorView(context, R.drawable.progress_bar_crossing, bugs, fill = true)

    private val following =
        ValueFollowing<Double> { share, arrival ->
            if (share == null) showNoShare() else showFraction(share.toFloat(), arrival)
        }

    /**
     * Whether a followed bar with no share moves, as for work that nothing counts yet, or is gone, as for one
     * whose byte measurement is absent.
     */
    var movesWithoutShare = false
        set(value) {
            if (field == value) return
            field = value
            if (showing !== counted) showNoShare()
        }

    /** The filled part's end, in pixels from the track's start, which a pushed fraction glides. */
    private val end = PixelGlide(::placeEnd)
    private var showing: Showing = Showing.Nothing
    private val counted = Showing.Counted()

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
        addView(rest)
        addView(filled)
        addView(crossing)
        addView(stop)
        for (child in listOf(rest, filled, crossing, stop)) child.visibility = INVISIBLE
    }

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
        for (view in listOf(filled, stop)) view.setPartColor(fillColor)
        rest.setPartColor(trackColor)
        // The drawing's piece is opaque and its track at ThemeOpacity.tintStrong, so the one tint colours both.
        crossing.setLayers(listOf(LoopingVectorView.Layer(tint = fillColor)))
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
        val shown = if (showing === counted) counted.fraction.toDouble() else null
        show(counted)
        counted.fraction = share
        end.moveTo(width * share, arrival.glide(shown, share.toDouble()))
    }

    /** Hides the bar while the byte measurement it needs is absent. */
    fun clearProgress() {
        show(Showing.Nothing)
    }

    private fun showNoShare() {
        if (movesWithoutShare) showMoving() else clearProgress()
    }

    /** Shows a piece crossing the track, while a step counts nothing. */
    fun showMoving() {
        show(Showing.Moving)
    }

    /** Swaps what the bar shows, which changes only when the kind of progress does. */
    private fun show(next: Showing) {
        if (showing == next) return
        end.stop()
        showing = next
        importantForAccessibility =
            if (next == Showing.Nothing) IMPORTANT_FOR_ACCESSIBILITY_NO else IMPORTANT_FOR_ACCESSIBILITY_YES
        val counted = if (next === counted) VISIBLE else INVISIBLE
        rest.visibility = counted
        filled.visibility = counted
        crossing.visibility = if (next == Showing.Moving) VISIBLE else INVISIBLE
        stop.visibility = if (next == Showing.Nothing) INVISIBLE else VISIBLE
    }

    override fun onMeasure(
        widthMeasureSpec: Int,
        heightMeasureSpec: Int,
    ) {
        countsViewMeasure(this)
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), height)
    }

    override fun onLayout(
        changed: Boolean,
        left: Int,
        top: Int,
        right: Int,
        bottom: Int,
    ) {
        countsViewLayout(this)
        val barWidth = right - left
        rest.layout(0, 0, barWidth, height)
        filled.layout(0, 0, barWidth, height)
        stop.layout(barWidth - height, 0, barWidth, height)
        crossing.layout(0, 0, barWidth, height)
        if (changed) placeCounted()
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
