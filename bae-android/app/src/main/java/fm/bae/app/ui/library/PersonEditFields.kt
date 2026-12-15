package fm.bae.app.ui.library

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.namesLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.name
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonPictures

/** The kept pictures with Browse sources… and Add picture…, which run again only when the kept pictures change. */
@Composable
internal fun KeptPicturesSection(
    pictures: State<BridgePersonPictures?>,
    actions: PersonEditActions,
) {
    val kept by remember(pictures) { derivedStateOf { pictures.value?.pictures.orEmpty() } }
    AndroidKeptPictures(kept, actions.pictures.onBrowse, actions.pictures.onAdd)
}

/** The control that picks the language of the bio and links, once the text names the languages. */
@Composable
internal fun LanguageSection(
    text: State<BridgePersonEditText?>,
    actions: PersonEditActions,
) {
    text.value?.languages?.let { languages ->
        AndroidEditSection(
            languages = remember(languages) { languages.map { it.name } },
            selected = languages.indexOfFirst { it.selected },
            onSelect = { actions.onLanguage(languages[it].tag) },
        )
    }
}

/** The person's name, with the source it came from, and the menu that picks another source's name. */
@Composable
internal fun NameField(
    headName: String,
    textRead: State<BridgePersonEditText?>,
    picked: PickedText?,
    menuRead: State<OpenMenu?>,
    actions: PersonEditActions,
) {
    val text = textRead.value
    val menu = menuRead.value
    val source = picked?.source ?: text?.nameSource
    AndroidSourceField(
        label = stringResource(R.string.artist_name),
        value = picked?.text ?: headName,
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
internal fun BioField(
    textRead: State<BridgePersonEditText?>,
    drafts: Map<String, PickedText>,
    menuRead: State<OpenMenu?>,
    actions: PersonEditActions,
) {
    val text = textRead.value
    val menu = menuRead.value
    val picked = text?.language?.let { drafts[it] }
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
internal fun LinksField(
    textRead: State<BridgePersonEditText?>,
    drafts: Map<String, PickedLinks>,
    menuRead: State<OpenMenu?>,
    actions: PersonEditActions,
) {
    val text = textRead.value
    val menu = menuRead.value
    val picked = text?.language?.let { drafts[it] }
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
