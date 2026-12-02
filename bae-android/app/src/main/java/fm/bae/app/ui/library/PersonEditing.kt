package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.data.answer
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.settings.ReadFailure
import uniffi.bae_bridge.BridgeLibraryLanguage
import uniffi.bae_bridge.BridgePersonEditText
import uniffi.bae_bridge.BridgePersonEditTextRequest
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonPicture

/** What the person editor shows of one person, as its reads answer. */
internal class PersonEditShown(
    val head: BridgePersonHead,
    val text: BridgePersonEditText?,
    val languages: List<BridgeLibraryLanguage>,
    val pictures: List<BridgePersonPicture>,
)

/**
 * The editor of [head]'s person: their pictures, name, the bio and links of one library language, other names and
 * linked records. Close leaves with no change; Save writes the person's changed other names in one edit and leaves.
 */
@Composable
internal fun PersonEditScreen(
    session: OpenLibrary,
    head: BridgePersonHead,
    onClose: () -> Unit,
) {
    val id = head.artistId
    var language by remember(id) { mutableStateOf<String?>(null) }
    var draft by remember(id) { mutableStateOf(PersonEditDraft()) }
    var browsing by remember(id) { mutableStateOf(false) }
    val texts = session.libraryQueries.personEditText
    val text by texts.state.collectAsState()
    DisposableEffect(id, language, session) {
        texts.activate(BridgePersonEditTextRequest(id, language))
        onDispose { texts.deactivate(BridgePersonEditTextRequest(id, language)) }
    }
    val languages = rememberPersonRead(session, id, "the library's languages") { it.libraryLanguages() }
    val pictures = rememberPersonRead(session, id, "a person's pictures") { it.personPictures(id) }
    val addPicture = rememberPictureAdder(session, id)
    if (browsing) {
        PersonPicturesScreen(session, id, onClose = { browsing = false })
        return
    }
    val original = head.alsoCreditedAs.orEmpty()
    val save = {
        draft.edit(original)?.let { edit ->
            session.messages.perform("edit person $id") { session.appHandle.editPerson(id, edit) }
        }
        onClose()
    }
    val failure = listOf(languages.state, pictures.state).firstNotNullOfOrNull { it as? LiveValue.Failed }
    PersonEditPage(
        shown =
            PersonEditShown(
                head = head,
                text = text.answer,
                languages = languages.value?.languages.orEmpty(),
                pictures = pictures.value?.pictures.orEmpty(),
            ),
        draft = draft,
        failure = failure,
        onRetry = { listOf(languages, pictures).forEach { it.watch() } },
        actions = PersonEditActions(onClose, save, { draft = it }, { language = it }, { browsing = true }, addPicture),
    )
}

/** What the editor's controls do. */
internal class PersonEditActions(
    val onClose: () -> Unit,
    val onSave: () -> Unit,
    val onDraft: (PersonEditDraft) -> Unit,
    val onLanguage: (String) -> Unit,
    val onBrowse: () -> Unit,
    val onAddPicture: () -> Unit,
)

/** The editor's screen: Close, the title and Save in its bar over the body, or the read's failure. */
@Composable
internal fun PersonEditPage(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    failure: LiveValue.Failed?,
    onRetry: () -> Unit,
    actions: PersonEditActions,
) {
    AndroidScreen(
        title = stringResource(R.string.person_edit_title),
        onBack = actions.onClose,
        backLabel = stringResource(R.string.close),
        closes = true,
        actions = {
            AndroidButton(
                onClick = actions.onSave,
                kind = ButtonKind.TEXT,
                enabled = draft.savable(shown.head.alsoCreditedAs.orEmpty()),
            ) { Text(stringResource(R.string.save)) }
        },
    ) {
        if (failure != null) {
            ReadFailure(error = failure.error, onRetry = onRetry)
        } else {
            PersonEditBody(shown, draft, actions)
        }
    }
}

/** The editor's fields and sections in a column the screen scrolls. */
@Composable
private fun PersonEditBody(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    actions: PersonEditActions,
) {
    val onDraft = actions.onDraft
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = ThemeSpace.section)
                .padding(top = ThemeSpace.group, bottom = ThemeSpace.page),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        Section(stringResource(R.string.person_pictures)) {
            KeptPictures(shown.pictures, actions.onBrowse, actions.onAddPicture)
        }
        SourceField(label = stringResource(R.string.artist_name), value = shown.head.name, source = null)
        LanguageControl(shown, actions.onLanguage)
        TextFields(shown.text)
        Section(stringResource(R.string.person_edit_other_names)) {
            OtherNames(
                names = draft.names(shown.head.alsoCreditedAs.orEmpty()),
                onRename = { key, text -> onDraft(draft.rename(key, text)) },
                onRemove = { onDraft(draft.remove(it)) },
                adding = draft.adding,
                onAddingChange = { onDraft(draft.typing(it)) },
                onAdd = { onDraft(draft.add()) },
            )
        }
        Section(stringResource(R.string.person_edit_linked_to)) { LinkedRecords(shown.head.linked) }
    }
}

/** A section: its label in tertiary text, then its [content] close under it. */
@Composable
private fun Section(
    title: String,
    content: @Composable () -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.group)) {
        EditSection(title)
        content()
    }
}

/** The control that picks which library language the bio and links show, with each language's own name. */
@Composable
private fun LanguageControl(
    shown: PersonEditShown,
    onLanguage: (String) -> Unit,
) {
    if (shown.languages.size < 2) return
    val selected = shown.languages.indexOfFirst { it.tag == shown.text?.language }.coerceAtLeast(0)
    AndroidSegmentedControl(
        options = shown.languages.map { it.name },
        selected = selected,
        onSelect = { onLanguage(shown.languages[it].tag) },
    )
}

/** The bio, with the source it came from, and the links of the language the editor shows. */
@Composable
private fun TextFields(text: BridgePersonEditText?) {
    SourceField(
        label = stringResource(R.string.person_edit_bio),
        value = text?.bio?.text.orEmpty(),
        source = text?.bio?.source?.siteName(),
    )
    SourceField(
        label = stringResource(R.string.person_links),
        value = LocalContext.current.namesLine(text?.links.orEmpty().map { it.site.name() }),
        source = null,
    )
}
