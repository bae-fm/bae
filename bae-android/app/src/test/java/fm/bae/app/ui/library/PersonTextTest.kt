package fm.bae.app.ui.library

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.bae_bridge.BridgePersonText
import java.util.Locale

class PersonTextTest {
    private fun text(language: String) = BridgePersonText(language = language, bio = null, links = emptyList())

    private val texts = listOf(text("en"), text("sv"))

    @Test
    fun `the device's language is shown when it is a library language`() {
        assertEquals("sv", pickPersonText(texts, listOf("en", "sv"), Locale.forLanguageTag("sv-SE"))?.language)
    }

    @Test
    fun `the library's first language is shown when the device's is not a library language`() {
        assertEquals("en", pickPersonText(texts, listOf("en", "sv"), Locale.forLanguageTag("de"))?.language)
    }

    @Test
    fun `nothing shows when the person keeps nothing in the language shown`() {
        assertNull(pickPersonText(listOf(text("en")), listOf("sv", "en"), Locale.forLanguageTag("sv")))
    }

    @Test
    fun `nothing shows while the library's languages have not arrived`() {
        assertNull(pickPersonText(texts, emptyList(), Locale.forLanguageTag("en")))
    }
}
