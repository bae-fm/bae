package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.data.PersonSectionRequest
import fm.bae.app.data.answer
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSection
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgePersonText
import uniffi.bae_bridge.BridgeWebLink
import java.util.Locale

/** The side of the small picture the bar shows once the header scrolls under it. */
private val BAR_PICTURE = 28.dp

/** A section whose whole list the person opened with See all, with the words that title the screen. */
internal data class PersonSeeAll(
    val artistId: String,
    val section: BridgePersonSectionKind,
    val title: String,
)

/**
 * A person's page: an artist's, a composer's or any credited person's. The bar shows the person's small picture and
 * name as the header scrolls under it; [onSeeAll] opens a section's whole list.
 */
@Composable
internal fun PersonScreen(
    session: OpenLibrary,
    artistId: String,
    onBack: () -> Unit,
    backLabel: String,
    onSelectAlbum: (String) -> Unit,
    onSelectWork: (String) -> Unit,
    onSeeAll: (PersonSeeAll) -> Unit,
) {
    val query by session.libraryQueries.person.state
        .collectAsState()
    DisposableEffect(artistId, session) {
        session.libraryQueries.person.activate(artistId)
        onDispose { session.libraryQueries.person.deactivate(artistId) }
    }
    val listState = rememberLazyListState()
    val head = query.answer
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        titleContent = head?.let { shown -> { PersonBarTitle(shown, rememberHeaderGone(listState)) } },
        tinted = listState.canScrollBackward,
    ) {
        DetailAnswer(
            query = query,
            loadFailed = R.string.person_load_failed,
            notFound = R.string.person_not_found,
            onRetry = session.libraryQueries.person::retry,
        ) { shown ->
            PersonPageOf(session, shown, listState, onSelectAlbum, onSelectWork, onSeeAll)
        }
    }
}

/** The page of the person [head] names, with the reads of its sections and its texts open while it shows. */
@Composable
private fun PersonPageOf(
    session: OpenLibrary,
    head: BridgePersonHead,
    listState: LazyListState,
    onSelectAlbum: (String) -> Unit,
    onSelectWork: (String) -> Unit,
    onSeeAll: (PersonSeeAll) -> Unit,
) {
    val context = LocalContext.current
    val uriHandler = LocalUriHandler.current
    var asking by remember(head.artistId) { mutableStateOf<BridgeWebLink?>(null) }
    PersonPageContent(
        head = head,
        text = rememberPersonText(session, head.artistId),
        sections = rememberPersonSections(session, head.artistId),
        state = listState,
        onSelectAlbum = onSelectAlbum,
        onSelectWork = onSelectWork,
        onSeeAll = { section ->
            val title = context.getString(R.string.person_see_all_title, section.title, head.name)
            onSeeAll(PersonSeeAll(head.artistId, section.kind, title))
        },
        onOpenLink = { link -> if (link.opensAtOnce) uriHandler.openUri(link.url) else asking = link },
    )
    asking?.let { link ->
        val close = { asking = null }
        AndroidDialog(
            onDismissRequest = close,
            parts =
                openLinkParts(
                    url = link.url,
                    onOpen = {
                        close()
                        uriHandler.openUri(link.url)
                    },
                    onDismiss = close,
                ),
        )
    }
}

/** The sections [artistId]'s page has, each with the read of its rows, open while the page shows them. */
@Composable
private fun rememberPersonSections(
    session: OpenLibrary,
    artistId: String,
): List<PersonSectionShown> {
    val sections = remember(session) { session.browserPages.personSections() }
    DisposableEffect(artistId, sections) {
        sections.activate(artistId)
        onDispose { sections.deactivate() }
    }
    val context = LocalContext.current
    return sections.state.answer?.sections.orEmpty().map { section ->
        key(section.kind) {
            rememberSectionShown(session, artistId, section, context.sectionTitle(section.kind))
        }
    }
}

/** The bio and links of [artistId] in the language the page shows, open while the page shows them. */
@Composable
private fun rememberPersonText(
    session: OpenLibrary,
    artistId: String,
): BridgePersonText? {
    val texts = remember(session) { session.browserPages.personTexts() }
    val languages = remember(session) { session.browserPages.libraryLanguages() }
    DisposableEffect(artistId, texts, languages) {
        texts.activate(artistId)
        languages.activate(Unit)
        onDispose {
            texts.deactivate()
            languages.deactivate()
        }
    }
    return pickPersonText(
        texts =
            texts.state.answer
                ?.texts
                .orEmpty(),
        libraryLanguages =
            languages.state.answer
                ?.languages
                .orEmpty(),
        deviceLanguage = Locale.getDefault(),
    )
}

/** The words of the heading over a section. */
internal fun Context.sectionTitle(kind: BridgePersonSectionKind): String =
    when (kind) {
        BridgePersonSectionKind.Albums -> getString(R.string.search_section_albums)
        BridgePersonSectionKind.Works -> getString(R.string.search_section_works)
        is BridgePersonSectionKind.Role -> creditRoleText(kind.heading)
    }

/** One section's rows, read in a window of their own, which stays open while the page shows the section. */
@Composable
private fun rememberSectionShown(
    session: OpenLibrary,
    artistId: String,
    section: BridgePersonSection,
    title: String,
): PersonSectionShown {
    val store = remember(session) { session.browserPages.personSection() }
    DisposableEffect(store, artistId, section.kind) {
        store.screenRows = PERSON_SECTION_ROWS
        store.activate(PersonSectionRequest(artistId, section.kind))
        store.reportVisibleRange(0, PERSON_SECTION_ROWS - 1)
        onDispose { store.deactivate() }
    }
    return PersonSectionShown(section.kind, title, section.count.toInt(), store::rowAt)
}

/**
 * The person's small picture and name in the bar, at a strength in step with how much of the header is gone: none
 * while the header shows whole, full once the header's picture and name are wholly gone.
 */
@Composable
internal fun PersonBarTitle(
    head: BridgePersonHead,
    strength: State<Float>,
) {
    Row(
        modifier = Modifier.graphicsLayer { alpha = strength.value },
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        PersonPicture(picture = head.picture, size = BAR_PICTURE, modifier = Modifier.size(BAR_PICTURE))
        Text(
            text = head.name,
            style = ThemeText.androidBarTitle.style,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** How much of the page's header, its first item, has scrolled out of view: 0 whole, 1 wholly gone. */
@Composable
internal fun rememberHeaderGone(listState: LazyListState): State<Float> =
    remember(listState) {
        derivedStateOf {
            val header = listState.layoutInfo.visibleItemsInfo.firstOrNull()
            when {
                listState.firstVisibleItemIndex > 0 -> 1f
                header == null || header.size <= 0 -> 0f
                else -> (listState.firstVisibleItemScrollOffset.toFloat() / header.size).coerceIn(0f, 1f)
            }
        }
    }

/** What the question a link to another site asks first says and offers: where the link goes, with Cancel and Open. */
@Composable
internal fun openLinkParts(
    url: String,
    onOpen: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.person_open_link),
        message = stringResource(R.string.person_link_goes_to, url),
        action = DialogAction(stringResource(R.string.person_open), onOpen),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
