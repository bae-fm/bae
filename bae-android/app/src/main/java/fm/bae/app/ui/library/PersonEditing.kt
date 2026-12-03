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
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.LiveValue
import fm.bae.app.data.answer
import fm.bae.app.displayError
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import uniffi.bae_bridge.BridgeFieldValue
import uniffi.bae_bridge.BridgeLibraryLanguages
import uniffi.bae_bridge.BridgeLookupCatalog
import uniffi.bae_bridge.BridgePersonEditText
import uniffi.bae_bridge.BridgePersonEditTextRequest
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonPictures
import uniffi.bae_bridge.BridgePersonSourceMenus

/** The library's languages, with the tag of the one the fields show, as core's answer names it. */
internal class LanguageChoice(
    val languages: BridgeLibraryLanguages?,
    val shown: String?,
)

/** The field whose source menu is open, with what the sources answer while it is. */
internal class OpenMenu(
    val field: EditField,
    val sources: SourcesShown,
)

/** What the person editor shows of one person, as its reads answer. */
internal class PersonEditShown(
    val head: BridgePersonHead,
    val text: BridgePersonEditText?,
    val pictures: BridgePersonPictures?,
    val language: LanguageChoice,
    val menu: OpenMenu?,
)

/**
 * The editor of [head]'s person: their pictures, name, the bio and links of one library language, other names and
 * linked records. Each field's menu takes a value from a source. Close leaves with no change; Save writes the
 * person's changes in one edit and leaves.
 */
@Composable
internal fun PersonEditScreen(
    session: OpenLibrary,
    head: BridgePersonHead,
    onClose: () -> Unit,
) {
    val id = head.artistId
    var draft by remember(id) { mutableStateOf(PersonEditDraft()) }
    var task by remember(id) { mutableStateOf<EditTask>(EditTask.None) }
    var pickedLanguage by remember(id) { mutableStateOf<String?>(null) }
    var openField by remember(id) { mutableStateOf<EditField?>(null) }
    val reads = rememberEditReads(session, id, pickedLanguage, openField != null)
    when (val shown = task) {
        EditTask.BrowsingPictures -> {
            PersonPicturesScreen(session, id, onClose = { task = EditTask.None })
            return
        }

        is EditTask.Linking -> {
            PersonLinkScreen(session, head, shown.catalog, onClose = { task = EditTask.None })
            return
        }

        EditTask.None -> {}
    }
    val addPicture = rememberPictureAdder(session, id)
    PersonEditPage(
        shown =
            PersonEditShown(
                head = head,
                text = reads.text,
                pictures = reads.pictures.value,
                language = LanguageChoice(reads.languages.value, reads.text?.language),
                menu = openField?.let { OpenMenu(it, reads.sourcesShown()) },
            ),
        draft = draft,
        failure = reads.failure,
        onRetry = reads::retry,
        actions =
            PersonEditActions(
                onClose = onClose,
                onSave = {
                    draft.edit()?.let { edit ->
                        session.messages.perform("edit person $id") { session.appHandle.editPerson(id, edit) }
                    }
                    onClose()
                },
                onDraft = { draft = it },
                onLanguage = { pickedLanguage = it },
                onOpenField = { openField = it },
                pictures =
                    PictureActions(
                        onBrowse = { task = EditTask.BrowsingPictures },
                        onAdd = addPicture,
                        onLink = { task = EditTask.Linking(it) },
                    ),
            ),
    )
}

/** The reads the editor shows, open while it shows. */
private class EditReads(
    val text: BridgePersonEditText?,
    val failedText: DisplayError?,
    val languages: SettingsRead<BridgeLibraryLanguages>,
    val pictures: SettingsRead<BridgePersonPictures>,
    val sources: SettingsRead<BridgePersonSourceMenus>?,
    private val retryText: () -> Unit,
) {
    /** The first read that failed, if one did. */
    val failure: DisplayError?
        get() =
            failedText
                ?: listOf(languages.state, pictures.state).firstNotNullOfOrNull { it as? LiveValue.Failed }?.error

    /** What the open field's menu draws of the sources read. */
    fun sourcesShown() = SourcesShown(sources?.value, sources?.state as? LiveValue.Failed) { sources?.watch() }

    fun retry() {
        retryText()
        languages.watch()
        pictures.watch()
    }
}

/**
 * The editor's reads for [artistId]: the text of the picked [language] (none until picked: core's first), and the
 * sources while [asks].
 */
@Composable
private fun rememberEditReads(
    session: OpenLibrary,
    artistId: String,
    language: String?,
    asks: Boolean,
): EditReads {
    val languages = rememberPersonRead(session, artistId, "the library's languages") { it.libraryLanguages() }
    val texts = session.libraryQueries.personEditText
    val text by texts.state.collectAsState()
    DisposableEffect(artistId, language, session) {
        val request = BridgePersonEditTextRequest(artistId, language)
        texts.activate(request)
        onDispose { texts.deactivate(request) }
    }
    val context = LocalContext.current
    return EditReads(
        text = text.answer,
        failedText = (text as? LiveQueryState.Failed)?.let { context.displayError(it.error) },
        languages = languages,
        pictures = rememberPersonRead(session, artistId, "a person's pictures") { it.personPictures(artistId) },
        sources = if (asks) rememberSourcesRead(session, artistId, text.answer?.language) else null,
        retryText = texts::retry,
    )
}

/** What the editor opens in its place: nothing, the pictures screen, or the search that links a catalog's record. */
private sealed interface EditTask {
    data object None : EditTask

    data object BrowsingPictures : EditTask

    data class Linking(
        val catalog: BridgeLookupCatalog,
    ) : EditTask
}

/** What the editor's controls do. */
internal class PersonEditActions(
    val onClose: () -> Unit,
    val onSave: () -> Unit,
    val onDraft: (PersonEditDraft) -> Unit,
    val onLanguage: (String) -> Unit,
    val onOpenField: (EditField?) -> Unit,
    val pictures: PictureActions,
)

/** What the editor's picture controls and its link controls do. */
internal class PictureActions(
    val onBrowse: () -> Unit,
    val onAdd: () -> Unit,
    val onLink: (BridgeLookupCatalog) -> Unit,
)

/** The editor's screen: Close, the title and Save in its bar over the body, or the read's failure. */
@Composable
internal fun PersonEditPage(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    failure: DisplayError?,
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
            ReadFailure(error = failure, onRetry = onRetry)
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
            KeptPictures(shown.pictures?.pictures.orEmpty(), actions.pictures.onBrowse, actions.pictures.onAdd)
        }
        NameField(shown, draft, actions)
        shown.language.languages?.takeIf { it.showsLanguageControl }?.let { languages ->
            AndroidSegmentedControl(
                options = languages.languages.map { it.name },
                selected = languages.languages.indexOfFirst { it.tag == shown.language.shown },
                onSelect = { actions.onLanguage(languages.languages[it].tag) },
            )
        }
        TextFields(shown, draft, actions)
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
        Section(stringResource(R.string.person_edit_linked_to)) {
            LinkedRecords(shown.head.linked, shown.head.unlinked, actions.pictures.onLink)
        }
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

/** The person's name, with the source it came from, and the menu that picks another source's name. */
@Composable
private fun NameField(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    actions: PersonEditActions,
) {
    val source = draft.name?.source ?: shown.text?.nameSource
    SourceField(
        label = stringResource(R.string.artist_name),
        value = draft.name?.text ?: shown.head.name,
        source = source?.siteName(),
        expanded = shown.menu?.field == EditField.NAME,
        onExpand = { open -> actions.onOpenField(if (open) EditField.NAME else null) },
    ) {
        shown.menu?.let { menu ->
            SourceMenuItems(menu.sources, EditField.NAME, source) { picked, value ->
                actions.onOpenField(null)
                (value as? BridgeFieldValue.Text)?.let { actions.onDraft(draft.pickName(PickedText(it.text, picked))) }
            }
        }
    }
}

/** The bio and the links of the language the editor shows, each with its source and the menu that picks another's. */
@Composable
private fun TextFields(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    actions: PersonEditActions,
) {
    BioField(shown, draft, actions)
    LinksField(shown, draft, actions)
}

/** The bio of the language the editor shows, with its source and the menu that picks another's. */
@Composable
private fun BioField(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    actions: PersonEditActions,
) {
    val language = shown.text?.language
    val bio = language?.let { draft.bios[it] }
    val bioSource = bio?.source ?: shown.text?.bio?.source
    SourceField(
        label = stringResource(R.string.person_edit_bio),
        value =
            bio?.text ?: shown.text
                ?.bio
                ?.text
                .orEmpty(),
        source = bioSource?.siteName(),
        expanded = shown.menu?.field == EditField.BIO,
        onExpand = { open -> actions.onOpenField(if (open) EditField.BIO else null) },
    ) {
        shown.menu?.let { menu ->
            SourceMenuItems(menu.sources, EditField.BIO, bioSource) { picked, value ->
                actions.onOpenField(null)
                if (language != null && value is BridgeFieldValue.Text) {
                    actions.onDraft(draft.pickBio(language, PickedText(value.text, picked)))
                }
            }
        }
    }
}

/** The links of the language the editor shows, with their source and the menu that picks another's. */
@Composable
private fun LinksField(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    actions: PersonEditActions,
) {
    val language = shown.text?.language
    val links = language?.let { draft.links[it] }
    val linksSource = links?.source ?: shown.text?.linksSource
    val storedLinks = shown.text?.links.orEmpty()
    val context = LocalContext.current
    SourceField(
        label = stringResource(R.string.person_links),
        value = links?.urls?.let(context::namesLine) ?: context.namesLine(storedLinks.map { it.site.name() }),
        source = linksSource?.siteName(),
        expanded = shown.menu?.field == EditField.LINKS,
        onExpand = { open -> actions.onOpenField(if (open) EditField.LINKS else null) },
    ) {
        shown.menu?.let { menu ->
            SourceMenuItems(menu.sources, EditField.LINKS, linksSource) { picked, value ->
                actions.onOpenField(null)
                if (language != null && value is BridgeFieldValue.Links) {
                    actions.onDraft(draft.pickLinks(language, PickedLinks(value.urls, picked)))
                }
            }
        }
    }
}

/**
 * The read of the source menus of [artistId]'s editor for the library [language] the text shows, open while a
 * field's menu is open; a menu waits on the text, which names the language, and a switch of language asks again.
 */
@Composable
private fun rememberSourcesRead(
    session: OpenLibrary,
    artistId: String,
    language: String?,
): SettingsRead<BridgePersonSourceMenus>? =
    language?.let {
        rememberPersonRead(session, artistId, "a person's source menus", listOf(it)) { library ->
            library.personSourceMenus(artistId, it)
        }
    }
