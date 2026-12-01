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
import fm.bae.app.data.Library
import fm.bae.app.data.ListPageState
import fm.bae.app.data.LiveValue
import fm.bae.app.data.PersonSectionRequest
import fm.bae.app.data.answer
import fm.bae.app.data.libraryLanguages
import fm.bae.app.data.personSections
import fm.bae.app.data.personTexts
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.screensubscription.PulledSubscription
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSection
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgeWebLink
import java.util.Locale

/** The side of the small picture the bar shows once the header scrolls under it. */
private val BAR_PICTURE = 28.dp

/** A section whose whole list the person opened with See all, with the words that title the screen. */
internal data class PersonSeeAll(
    val request: PersonSectionRequest,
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
    var task by remember(artistId) { mutableStateOf<ArtistTask>(ArtistTask.None) }
    if (head != null && task == ArtistTask.PickingMerge) {
        ArtistMergeScreen(
            session = session,
            artist = head,
            onPick = { task = ArtistTask.ConfirmingMerge(it) },
            onBack = { task = ArtistTask.None },
        )
        return
    }
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        titleContent = head?.let { shown -> { PersonBarTitle(shown, rememberHeaderGone(listState)) } },
        tinted = { listState.canScrollBackward },
        actions = {
            if (head != null) {
                ArtistOptionsMenu(
                    onEdit = { task = ArtistTask.Editing },
                    onMerge = { task = ArtistTask.PickingMerge },
                )
            }
        },
    ) {
        if (head != null) PersonTaskDialogs(session, head, task, onDone = { task = ArtistTask.None })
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

/** The dialog the page's [task] opens over it: the person's edit, or the name a merge keeps. */
@Composable
private fun PersonTaskDialogs(
    session: OpenLibrary,
    person: BridgePersonHead,
    task: ArtistTask,
    onDone: () -> Unit,
) {
    when (task) {
        ArtistTask.Editing -> {
            ArtistEditDialog(
                artist = person,
                onSave = { name, picture ->
                    session.messages.perform("edit artist ${person.artistId}") {
                        session.appHandle.editArtist(person.artistId, name, picture)
                    }
                },
                onDismiss = onDone,
                onUnreadablePicture = session.messages::show,
            )
        }

        is ArtistTask.ConfirmingMerge -> {
            ArtistMergeDialog(
                artist = person,
                other = task.other,
                onMerge = { kept ->
                    session.messages.perform("merge artist ${person.artistId} with ${task.other.artistId}") {
                        session.appHandle.mergeArtists(person.artistId, task.other.artistId, kept)
                    }
                },
                onDismiss = onDone,
            )
        }

        ArtistTask.None, ArtistTask.PickingMerge -> {}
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
    val id = head.artistId
    val sections = rememberPersonRead(session, id, "a person's sections") { it.personSections(id) }
    val texts = rememberPersonRead(session, id, "a person's texts") { it.personTexts(id) }
    val languages = rememberPersonRead(session, id, "the library's languages") { it.libraryLanguages() }
    val failure = listOf(sections, texts, languages).firstNotNullOfOrNull { it.state as? LiveValue.Failed }
    if (failure != null) {
        ReadFailure(error = failure.error, onRetry = { listOf(sections, texts, languages).forEach { it.watch() } })
        return
    }
    val shown = rememberSectionsShown(session, id, sections.value?.sections.orEmpty())
    PersonPageContent(
        head = head,
        text =
            pickPersonText(
                texts = texts.value?.texts.orEmpty(),
                libraryLanguages = languages.value?.languages.orEmpty(),
                deviceLanguage = Locale.getDefault(),
            ),
        sections = shown,
        state = listState,
        onSelectAlbum = onSelectAlbum,
        onSelectWork = onSelectWork,
        onSeeAll = { section ->
            val title = context.getString(R.string.person_see_all_title, section.title, head.name)
            onSeeAll(PersonSeeAll(PersonSectionRequest(head.artistId, section.kind), title))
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

/** One live read of [artistId]'s page, open while the page shows, with Retry when it fails. */
@Composable
private fun <Value> rememberPersonRead(
    session: OpenLibrary,
    artistId: String,
    what: String,
    subscribe: (Library) -> PulledSubscription<Value>,
): SettingsRead<Value> {
    val scope = rememberScreenScope()
    val read =
        remember(session, scope, artistId) {
            SettingsRead(what, session.errors, scope) { subscribe(session.library) }
        }
    DisposableEffect(read) {
        read.watch()
        onDispose { read.stop() }
    }
    return read
}

/** The sections [sections] lists, each with the read of its rows, open while the page shows them. */
@Composable
private fun rememberSectionsShown(
    session: OpenLibrary,
    artistId: String,
    sections: List<BridgePersonSection>,
): List<PersonSectionShown> {
    val context = LocalContext.current
    return sections.map { section ->
        key(section.kind) {
            rememberSectionShown(session, artistId, section, context.sectionTitle(section.kind))
        }
    }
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
    val failure = (store.state as? ListPageState.Failed)?.error
    return PersonSectionShown(section.kind, title, section.count.toInt(), failure, store::rowAt)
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
