package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.namesLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.name
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/** The field whose source menu is open, with what the sources answer while it is. */
class OpenMenu(
    val field: EditField,
    val sources: SourcesShown,
)

/** What the person editor shows of one person, as its reads answer. */
class PersonEditShown(
    val head: BridgePersonHead,
    val text: BridgePersonEditText?,
    val pictures: BridgePersonPictures?,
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
    modifier: Modifier = Modifier,
    onClose: () -> Unit,
) {
    val id = head.personId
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
            PersonLinkScreen(
                session,
                head,
                shown.catalog,
                onClose = { task = EditTask.None },
                modifier = modifier.countsLayout("PersonEditScreen"),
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
    PersonEditPage(
        modifier = modifier.countsLayout("PersonEditScreen"),
        shown =
            PersonEditShown(
                head = head,
                text = reads.text,
                pictures = reads.pictures.value,
                menu = openField?.let { OpenMenu(it, reads.sourcesShown()) },
            ),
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
        messages.perform("edit person $id") { people.editPerson(id, edit) }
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
fun PersonEditPage(
    shown: PersonEditShown,
    draft: PersonEditDraft,
    failure: DisplayError?,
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
        modifier = modifier.countsLayout("PersonEditPage"),
    ) {
        if (failure != null) {
            AndroidNotice(failure, look = NoticeLook.CENTERED, action = failure.retryAction(onClick = onRetry))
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
                .padding(top = ThemeSpace.group, bottom = ThemeSpace.page)
                .countsLayout("PersonEditBody"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        Section(stringResource(R.string.person_pictures)) {
            AndroidKeptPictures(shown.pictures?.pictures.orEmpty(), actions.pictures.onBrowse, actions.pictures.onAdd)
        }
        // Each field takes only what it shows, so that another read's answer or another field's change skips it.
        NameField(shown.head, shown.text, draft.name, shown.menuOf(EditField.NAME), actions)
        shown.text?.languages?.let { languages ->
            AndroidEditSection(
                languages = remember(languages) { languages.map { it.name } },
                selected = languages.indexOfFirst { it.selected },
                onSelect = { actions.onLanguage(languages[it].tag) },
            )
        }
        val language = shown.text?.language
        BioField(shown.text, language?.let { draft.bios[it] }, shown.menuOf(EditField.BIO), actions)
        LinksField(shown.text, language?.let { draft.links[it] }, shown.menuOf(EditField.LINKS), actions)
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
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.padding(top = ThemeSpace.compact).countsLayout("Section"),
    ) {
        AndroidEditSection(title)
        content()
    }
}

/** The open menu when it is [field]'s. */
private fun PersonEditShown.menuOf(field: EditField): OpenMenu? = menu?.takeIf { it.field == field }

/** The person's name, with the source it came from, and the menu that picks another source's name. */
@Composable
private fun NameField(
    head: BridgePersonHead,
    text: BridgePersonEditText?,
    picked: PickedText?,
    menu: OpenMenu?,
    actions: PersonEditActions,
) {
    val source = picked?.source ?: text?.nameSource
    AndroidSourceField(
        label = stringResource(R.string.artist_name),
        value = picked?.text ?: head.name,
        source = source?.siteName(),
        expanded = menu != null,
        onExpand = { open -> actions.onOpenField(if (open) EditField.NAME else null) },
        modifier = Modifier.countsLayout("NameField"),
    ) {
        menu?.let { open ->
            TextMenuItems(open.sources, EditField.NAME, { it.name }, source) { from, name ->
                actions.onOpenField(null)
                actions.onDraft { it.pickName(PickedText(name, from)) }
            }
        }
    }
}

/** The bio of the language the editor shows, with its source and the menu that picks another's. */
@Composable
private fun BioField(
    text: BridgePersonEditText?,
    picked: PickedText?,
    menu: OpenMenu?,
    actions: PersonEditActions,
) {
    val bioSource = picked?.source ?: text?.bio?.source
    AndroidSourceField(
        label = stringResource(R.string.person_edit_bio),
        value = picked?.text ?: text?.bio?.text.orEmpty(),
        source = bioSource?.siteName(),
        expanded = menu != null,
        onExpand = { open -> actions.onOpenField(if (open) EditField.BIO else null) },
        modifier = Modifier.countsLayout("BioField"),
    ) {
        menu?.let { open ->
            // The menu waits for the text, which names the language a pick fills.
            text?.let { shown ->
                TextMenuItems(open.sources, EditField.BIO, { it.bio }, bioSource) { from, value ->
                    actions.onOpenField(null)
                    actions.onDraft { it.pickBio(shown.language, PickedText(value, from)) }
                }
            } ?: AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
        }
    }
}

/** The links of the language the editor shows, with their source and the menu that picks another's. */
@Composable
private fun LinksField(
    text: BridgePersonEditText?,
    picked: PickedLinks?,
    menu: OpenMenu?,
    actions: PersonEditActions,
) {
    val linksSource = picked?.source ?: text?.linksSource
    val storedLinks = text?.links.orEmpty()
    val context = LocalContext.current
    AndroidSourceField(
        label = stringResource(R.string.person_links),
        value = picked?.urls?.let(context::namesLine) ?: context.namesLine(storedLinks.map { it.site.name() }),
        source = linksSource?.siteName(),
        expanded = menu != null,
        onExpand = { open -> actions.onOpenField(if (open) EditField.LINKS else null) },
        modifier = Modifier.countsLayout("LinksField"),
    ) {
        menu?.let { open ->
            // The menu waits for the text, which names the language a pick fills.
            text?.let { shown ->
                LinksMenuItems(open.sources, linksSource) { from, urls ->
                    actions.onOpenField(null)
                    actions.onDraft { it.pickLinks(shown.language, PickedLinks(urls, from)) }
                }
            } ?: AndroidSpinner(modifier = Modifier.padding(ThemeSpace.group))
        }
    }
}
