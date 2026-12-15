package fm.bae.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeDurationClock
import java.util.Locale

/** A label's [ClockText] renders a clock again only when the clock or the locale changes. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ClockLabelTextTest {
    private fun clock(seconds: UInt) = BridgeDurationClock(negative = false, hours = null, minutes = 1u, seconds = seconds)

    @Test
    fun noClockIsNoWords() {
        assertEquals("", ClockText().text(null, Locale.US))
    }

    @Test
    fun aClockRendersAgainOnlyWhenItOrTheLocaleChanges() {
        val label = ClockText()
        val first = label.text(clock(5u), Locale.US)
        assertEquals("1:05", first)

        assertSame(first, label.text(clock(5u), Locale.US))
        assertEquals("1:06", label.text(clock(6u), Locale.US))
        assertEquals("1:06", label.text(clock(6u), Locale.forLanguageTag("de-DE")))
    }
}
