package fm.bae.app.ui.library

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.DisplayError
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.LiveValue
import fm.bae.app.data.answer
import fm.bae.app.data.collectShownFor
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.settings.SettingsRead
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSourceMenus

/** The reads the editor shows, open while it shows. */
internal class PersonEditReads(
    val text: BridgePersonEditText?,
    val failedText: DisplayError?,
    val pictures: SettingsRead<BridgePersonPictures>,
    val sources: SettingsRead<BridgePersonSourceMenus>?,
    private val retryText: () -> Unit,
) {
    /** The first read that failed, if one did. */
    val failure: DisplayError?
        get() =
            failedText ?: (pictures.state as? LiveValue.Failed)?.error

    /** What the open field's menu draws of the sources read. */
    fun sourcesShown() = SourcesShown({ sources?.state }) { sources?.watch() }

    fun retry() {
        retryText()
        pictures.watch()
    }
}

/**
 * The editor's reads for [personId]: the text of the picked [language] (none until picked: core's first), and the
 * sources while [asks].
 */
@Composable
internal fun rememberEditReads(
    session: OpenLibrary,
    personId: String,
    language: String?,
    asks: Boolean,
): PersonEditReads {
    val texts = session.libraryQueries.personEditText
    val request = BridgePersonEditTextRequest(personId, language)
    val text by texts.collectShownFor(request)
    // The read closes only when the editor leaves, so a change of language keeps the text shown until the new one's
    // answers. The editor closes it with the request it opened it with last.
    val opened by rememberUpdatedState(request)
    DisposableEffect(personId, language, session) {
        texts.activate(request)
        onDispose {}
    }
    DisposableEffect(personId, session) {
        onDispose { texts.deactivate(opened) }
    }
    val context = LocalContext.current
    return PersonEditReads(
        text = text.answer,
        failedText = (text as? LiveQueryState.Failed)?.let { context.displayError(it.error) },
        pictures = rememberPersonRead(session, personId, "a person's pictures") { it.personPictures(personId) },
        sources = if (asks) rememberSourcesRead(session, personId, language) else null,
        retryText = texts::retry,
    )
}

/**
 * The read of the source menus of [personId]'s editor for the library [language] the person picked (none until
 * picked: core's first, as for the text), open while a field's menu is open; a switch of language asks again.
 */
@Composable
private fun rememberSourcesRead(
    session: OpenLibrary,
    personId: String,
    language: String?,
): SettingsRead<BridgePersonSourceMenus> =
    rememberPersonRead(session, personId, "a person's source menus", listOf(language)) { library ->
        library.personSourceMenus(personId, language)
    }
