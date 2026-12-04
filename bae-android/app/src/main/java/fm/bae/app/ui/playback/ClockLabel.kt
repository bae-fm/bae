package fm.bae.app.ui.playback

import android.content.Context
import android.graphics.Typeface
import android.util.TypedValue
import android.view.ViewGroup
import android.widget.TextView
import fm.bae.app.ClockText
import fm.bae.app.clockText
import fm.bae.app.currentLocale
import uniffi.bae_bridge.BridgeDurationClock
import java.util.Locale
import kotlin.math.ceil

private const val TIME_LABEL_TEXT_SIZE_SP = 11f

/**
 * A time label in the body face, its digits all one width, on one line that hugs the line it labels. Its
 * width fits [widest], the widest clock it can show, and its height is its text's own line, as the board
 * draws it, with no padding for taller glyphs, so new words draw the label again and lay nothing out.
 */
internal class ClockLabel(
    context: Context,
    private val widest: BridgeDurationClock,
    gravity: Int,
) : TextView(context) {
    private val clock = ClockText()
    private var fitted: Locale? = null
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
        fit(context.currentLocale())
    }

    /** Shows [shown], rendering it again only when it or the locale changed. Returns whether the words changed. */
    fun show(shown: BridgeDurationClock?): Boolean {
        val locale = context.currentLocale()
        val words = clock.text(shown, locale)
        if (fitted != locale) fit(locale)
        if (words == shownWords) return false
        shownWords = words
        text = words
        return true
    }

    private fun fit(locale: Locale) {
        fitted = locale
        val width = ceil(paint.measureText(clockText(widest, locale))).toInt()
        layoutParams = layoutParams.apply { this.width = width }
    }
}
