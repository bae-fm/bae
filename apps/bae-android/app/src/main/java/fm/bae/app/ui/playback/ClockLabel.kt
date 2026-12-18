package fm.bae.app.ui.playback

import android.content.Context
import android.graphics.Typeface
import android.util.TypedValue
import android.view.ViewGroup
import android.widget.TextView
import fm.bae.app.ClockText
import fm.bae.app.clockText
import fm.bae.app.currentLocale
import fm.bae.app.ui.work.countsViewLayout
import fm.bae.app.ui.work.countsViewMeasure
import uniffi.bae_bridge_shared.BridgeDurationClock
import java.util.Locale
import kotlin.math.ceil

private const val TIME_LABEL_TEXT_SIZE_SP = 11f

/** The label has no clock to fit, so it takes no width. */
internal const val NO_CLOCK = -1

private const val SHAPE_HOURS = 10
private const val SHORT_MINUTES = 1
private const val LONG_MINUTES = 2
private const val DIGITS = 10UL
private const val NINE = 9u
private const val MAX_MINUTE = 59u

/**
 * The shape of [clock]: how many digits its hours have (none without hours), and how many its minutes. Digits
 * share one width, so two clocks of one shape are as wide as each other, and a clock of another shape fits
 * no label sized for this one.
 */
internal fun clockShape(clock: BridgeDurationClock): Int {
    val hours = clock.hours ?: return if (clock.minutes >= 10u) LONG_MINUTES else SHORT_MINUTES
    var digits = 1
    var rest = hours / DIGITS
    while (rest > 0uL) {
        digits += 1
        rest /= DIGITS
    }
    return digits * SHAPE_HOURS + LONG_MINUTES
}

/** The widest clock of [shape], with a minus sign if [negative]. */
private fun widestOf(
    shape: Int,
    negative: Boolean,
): BridgeDurationClock {
    val hourDigits = shape / SHAPE_HOURS
    val hours = if (hourDigits > 0) "9".repeat(hourDigits).toULong() else null
    val minutes = if (hours != null || shape % SHAPE_HOURS == LONG_MINUTES) MAX_MINUTE else NINE
    return BridgeDurationClock(negative = negative, hours = hours, minutes = minutes, seconds = MAX_MINUTE)
}

/**
 * A time label in the body face, its digits all one width, on one line that hugs the line it labels. Its
 * width fits the widest clock of the [clockShape] it is given, with a minus sign only when the clock it shows has
 * one. So the width changes when a clock gains a digit (a new track, or a position that reaches ten minutes or an
 * hour) or a minus sign (the person switches to the remaining time), and not with each tick. Its height is its
 * text's own line, as the board draws it, with no padding for taller glyphs, so new words draw the label
 * again and lay nothing out.
 */
class ClockLabel(
    context: Context,
    gravity: Int,
) : TextView(context) {
    private val clock = ClockText()
    private var fitted: Locale? = null
    private var fittedShape = NO_CLOCK
    private var fittedNegative = false
    private var shownWords = ""

    init {
        typeface = Typeface.DEFAULT
        fontFeatureSettings = "tnum"
        setTextSize(TypedValue.COMPLEX_UNIT_SP, TIME_LABEL_TEXT_SIZE_SP)
        includeFontPadding = false
        isSingleLine = true
        this.gravity = gravity
        val metrics = paint.fontMetricsInt
        layoutParams = ViewGroup.LayoutParams(0, metrics.descent - metrics.ascent)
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

    /**
     * Shows [shown] in a label fitted to [shape], rendering the clock again only when it or the locale changed.
     * Returns whether the words changed.
     */
    fun show(
        shown: BridgeDurationClock?,
        shape: Int,
    ): Boolean {
        val locale = context.currentLocale()
        val words = clock.text(shown, locale)
        val negative = shown?.negative == true
        if (fitted != locale || fittedShape != shape || fittedNegative != negative) fit(locale, shape, negative)
        if (words == shownWords) return false
        shownWords = words
        text = words
        return true
    }

    private fun fit(
        locale: Locale,
        shape: Int,
        negative: Boolean,
    ) {
        fitted = locale
        fittedShape = shape
        fittedNegative = negative
        val width =
            if (shape == NO_CLOCK) 0 else ceil(paint.measureText(clockText(widestOf(shape, negative), locale))).toInt()
        layoutParams = layoutParams.apply { this.width = width }
    }
}
