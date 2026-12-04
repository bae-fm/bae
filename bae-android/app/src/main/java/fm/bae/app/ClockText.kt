package fm.bae.app

import uniffi.bae_bridge.BridgeDurationClock
import java.util.Locale

/**
 * One clock label's text, rendered again only when its clock or the locale changes. A view that shows a
 * playing position reads it on every display frame, while the clock that core makes from it changes once
 * a second, so rendering each frame's clock would format the same text again many times a second. Each
 * label keeps its own `ClockText`.
 */
internal class ClockText {
    private var rendered: Rendered? = null

    private class Rendered(
        val clock: BridgeDurationClock,
        val locale: Locale,
        val text: String,
    )

    /** The label's text for [clock] in [locale]; "" for no clock. */
    fun text(
        clock: BridgeDurationClock?,
        locale: Locale,
    ): String {
        if (clock == null) return ""
        val reusable = rendered?.takeIf { it.clock == clock && it.locale == locale }
        return reusable?.text ?: clockText(clock, locale).also { rendered = Rendered(clock, locale, it) }
    }
}
