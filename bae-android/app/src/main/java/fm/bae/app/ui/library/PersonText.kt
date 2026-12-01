package fm.bae.app.ui.library

import uniffi.bae_bridge.BridgePersonText
import java.util.Locale

/**
 * The bio and links the page shows: those kept in the device's language when it is one of the library's languages,
 * else those of the library's first language. Null when the person keeps nothing in that language.
 */
internal fun pickPersonText(
    texts: List<BridgePersonText>,
    libraryLanguages: List<String>,
    deviceLanguage: Locale,
): BridgePersonText? {
    val device = deviceLanguage.toLanguageTag()
    val shown =
        libraryLanguages.firstOrNull { it.equals(device, ignoreCase = true) }
            ?: libraryLanguages.firstOrNull {
                Locale.forLanguageTag(it).language == deviceLanguage.language
            }
            ?: libraryLanguages.firstOrNull()
    return texts.firstOrNull { it.language == shown }
}
