package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.name
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

/** The field whose source menu is open, with what the sources answer while it is. */
class OpenMenu(
    val field: EditField,
    val sources: SourcesShown,
)

/**
 * What the person editor shows of one person: the [head] as a value, and each read as a state that the field showing
 * it reads, so that an answer runs that field and no composable that passes it on.
 */
class PersonEditShown(
    val head: BridgePersonHead,
    val text: State<BridgePersonEditText?>,
    val pictures: State<BridgePersonPictures?>,
    val menu: State<OpenMenu?>,
    val discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
)

/**
 * The editor of [head]'s person: their pictures, name, the bio and links of one library language, other names and
 * linked records. Each field's menu takes a value from a source. Close leaves with no change; Save writes the
 * person's changes in one edit and leaves.
 */
@Composable
internal fun AndroidLibraryPersonEditContainer(
    session: OpenLibrary,
    head: BridgePersonHead,
    modifier: Modifier = Modifier,
    onClose: () -> Unit,
) {
    val id = head.personId
    var draft by remember(id) { mutableStateOf(PersonEditDraft()) }
    var task by remember(id) { mutableStateOf<EditTask>(EditTask.None) }
    var pickedLanguage by remember(id) { mutableStateOf<String?>(null) }
    var openField by remember(id) { mutableStateOf<EditField?>(null) }
    val reads = rememberEditReads(session, id, pickedLanguage, openField != null)
    // Derived, so that a field runs again only when the menu opens or closes on it.
    val menu =
        remember(reads) { derivedStateOf { openField?.let { OpenMenu(it, reads.sourcesShown()) } } }
    when (val shown = task) {
        EditTask.BrowsingPictures -> {
            AndroidLibraryPersonPictures(session, id, onClose = { task = EditTask.None })
            return
        }

        is EditTask.Linking -> {
            PersonLinkScreen(
                session,
                head,
                shown.catalog,
                onClose = { task = EditTask.None },
                modifier = modifier.countsLayout("AndroidLibraryPersonEditContainer"),
            )
            return
        }

        EditTask.None -> {}
    }
    val addPicture = rememberPictureAdder(session, id)
    // Kept, so that a field whose values stand is skipped as the editor's other reads answer.
    val actions =
        remember(session, id, onClose, addPicture) {
            PersonEditActions(
                onClose = onClose,
                onSave = {
                    session.savePersonEdit(id, draft)
                    onClose()
                },
                onDraft = { change -> draft = change(draft) },
                onLanguage = { pickedLanguage = it },
                onOpenField = { openField = it },
                pictures =
                    PictureActions(
                        onBrowse = { task = EditTask.BrowsingPictures },
                        onAdd = addPicture,
                        onLink = { task = EditTask.Linking(it) },
                    ),
            )
        }
    AndroidLibraryPersonEdit(
        modifier = modifier.countsLayout("AndroidLibraryPersonEditContainer"),
        shown = PersonEditShown(head = head, text = reads.text, pictures = reads.picturesShown, menu = menu),
        draft = draft,
        failure = reads.failure,
        onRetry = reads::retry,
        actions = actions,
    )
}

/** Writes the changes [draft] makes to the person [id] in one edit; a draft that changes nothing writes nothing. */
private fun OpenLibrary.savePersonEdit(
    id: String,
    draft: PersonEditDraft,
) {
    draft.edit()?.let { edit ->
        val people = appHandle.peopleArea
        messages.perform("edit person", about = id) { people.editPerson(id, edit) }
    }
}

/** What the editor opens in its place: nothing, the pictures screen, or the search that links a catalog's record. */
private sealed interface EditTask {
    data object None : EditTask

    data object BrowsingPictures : EditTask

    data class Linking(
        val catalog: BridgeLookupCatalog,
    ) : EditTask
}

/** What the editor's controls do. [onDraft] changes the draft as the draft stands when a control calls it. */
class PersonEditActions(
    val onClose: () -> Unit,
    val onSave: () -> Unit,
    val onDraft: ((PersonEditDraft) -> PersonEditDraft) -> Unit,
    val onLanguage: (String) -> Unit,
    val onOpenField: (EditField?) -> Unit,
    val pictures: PictureActions,
)

/** What the editor's picture controls and its link controls do. */
class PictureActions(
    val onBrowse: () -> Unit,
    val onAdd: () -> Unit,
    val onLink: (BridgeLookupCatalog) -> Unit,
)

/** The editor's screen: Close, the title and Save in its bar over the body, or the read's failure. */
@Composable
fun AndroidLibraryPersonEdit(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    failure: State<DisplayError?>,
    onRetry: () -> Unit,
    actions: PersonEditActions,
    modifier: Modifier = Modifier,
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
                enabled = draft.savable(shown.head.alsoKnownAs.orEmpty()),
            ) { Text(stringResource(R.string.save)) }
        },
        modifier = modifier.countsLayout("AndroidLibraryPersonEdit"),
    ) {
        PersonEditContent(shown, draft, failure, onRetry, actions)
    }
}

/** The editor's body, or the failure of a read in its place. */
@Composable
private fun PersonEditContent(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    failure: State<DisplayError?>,
    onRetry: () -> Unit,
    actions: PersonEditActions,
) {
    val failed = failure.value
    if (failed != null) {
        AndroidNotice(failed, look = NoticeLook.CENTERED, action = failed.retryAction(onClick = onRetry))
    } else {
        AndroidEditForm(shown, draft, actions)
    }
}

/** The editor's fields and sections in a column the screen scrolls. */
@Composable
private fun AndroidEditForm(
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
                .padding(top = ThemeSpace.group, bottom = ThemeSpace.page)
                .countsLayout("AndroidEditForm"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        Section(stringResource(R.string.person_pictures)) {
            KeptPicturesSection(shown.pictures, actions)
        }
        // Each field reads only what it shows, so that another read's answer or another field's change skips it.
        NameField(shown.head.name, shown.text, draft.name, shown.menuOf(EditField.NAME), actions)
        LanguageSection(shown.text, actions)
        BioField(shown.text, draft.bios, shown.menuOf(EditField.BIO), actions)
        Column {
            LinksField(shown.text, draft.links, shown.menuOf(EditField.LINKS), actions)
            FieldsDiscogsNotice(shown, draft)
        }
        Section(stringResource(R.string.person_edit_other_names)) {
            AndroidOtherNames(
                names = draft.names(shown.head.alsoKnownAs.orEmpty()),
                onRename = { key, text -> onDraft { it.rename(key, text) } },
                onRemove = { key -> onDraft { it.remove(key) } },
                adding = draft.adding,
                onAddingChange = { text -> onDraft { it.typing(text) } },
                onAdd = { onDraft { it.add() } },
            )
        }
        Section(stringResource(R.string.person_edit_linked_to)) {
            AndroidLinkedRecords(shown.head.linked, shown.head.unlinked, actions.pictures.onLink)
        }
    }
}

/** Discogs' data notice after the fields, while one shows a value from Discogs. */
@Composable
private fun FieldsDiscogsNotice(
    shown: PersonEditShown,
    draft: PersonEditDraft,
) {
    val page = shown.text.value?.let(draft::discogsPage) ?: return
    Box(modifier = Modifier.countsLayout("FieldsDiscogsNotice")) {
        AndroidDiscogsDataNotice(words = shown.discogsDataNotice(), page = page, inset = 0.dp)
    }
}

/** A section: its label in tertiary text, then its [content] close under it. */
@Composable
private fun Section(
    title: String,
    content: @Composable () -> Unit,
) {
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.padding(top = ThemeSpace.compact).countsLayout("Section"),
    ) {
        AndroidEditSection(title)
        content()
    }
}

/** The open menu when it is [field]'s, as a state that changes only when the menu opens or closes on [field]. */
@Composable
private fun PersonEditShown.menuOf(field: EditField): State<OpenMenu?> =
    remember(menu, field) { derivedStateOf { menu.value?.takeIf { it.field == field } } }
