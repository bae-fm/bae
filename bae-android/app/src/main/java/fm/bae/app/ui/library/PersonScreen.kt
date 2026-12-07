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
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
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
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.PulledSubscription
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSection
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgeWebLink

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
    personId: String,
    onBack: () -> Unit,
    backLabel: String,
    opens: PersonOpens,
    modifier: Modifier = Modifier,
    onSeeAll: (PersonSeeAll) -> Unit,
) {
    val query by session.libraryQueries.person.state
        .collectAsState()
    DisposableEffect(personId, session) {
        session.libraryQueries.person.activate(personId)
        onDispose { session.libraryQueries.person.deactivate(personId) }
    }
    val listState = rememberLazyListState()
    val head = query.answer
    var task by remember(personId) { mutableStateOf<ArtistTask>(ArtistTask.None) }
    if (head != null && task == ArtistTask.Editing) {
        PersonEditScreen(
            session = session,
            head = head,
            onClose = { task = ArtistTask.None },
            modifier = modifier.countsLayout("PersonScreen"),
        )
        return
    }
    if (head != null && task == ArtistTask.PickingMerge) {
        PersonMergeScreen(
            session = session,
            person = head,
            onPick = { task = ArtistTask.ConfirmingMerge(it) },
            onBack = { task = ArtistTask.None },
            modifier = modifier.countsLayout("PersonScreen"),
        )
        return
    }
    AndroidDetailScreen(
        modifier = modifier.countsLayout("PersonScreen"),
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
            PersonPageOf(session, shown, listState, opens, onSeeAll)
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
        is ArtistTask.ConfirmingMerge -> {
            PersonMergeDialog(
                session = session,
                person = person,
                other = task.other,
                onMerge = { kept ->
                    val otherId = task.other.found.artist.personId
                    session.messages.perform("merge artist ${person.personId} with $otherId") {
                        session.appHandle.mergePeople(person.personId, otherId, kept)
                    }
                },
                onDismiss = onDone,
            )
        }

        ArtistTask.None, ArtistTask.Editing, ArtistTask.PickingMerge -> {}
    }
}

/** The page of the person [head] names, with the reads of its sections and its texts open while it shows. */
@Composable
private fun PersonPageOf(
    session: OpenLibrary,
    head: BridgePersonHead,
    listState: LazyListState,
    opens: PersonOpens,
    onSeeAll: (PersonSeeAll) -> Unit,
) {
    val resources = LocalResources.current
    val uriHandler = LocalUriHandler.current
    var asking by remember(head.personId) { mutableStateOf<BridgeWebLink?>(null) }
    val id = head.personId
    val sections = rememberPersonRead(session, id, "a person's sections") { it.personSections(id) }
    val deviceLanguage = LocalConfiguration.current.locales[0].toLanguageTag()
    val text = rememberPersonRead(session, id, "a person's text") { it.personShownText(id, deviceLanguage) }
    val failure = listOf(sections, text).firstNotNullOfOrNull { it.state as? LiveValue.Failed }
    if (failure != null) {
        ReadFailure(error = failure.error, onRetry = {
            listOf(sections, text).forEach { it.watch() }
        }, modifier = Modifier.countsLayout("PersonPageOf"))
        return
    }
    val shown = rememberSectionsShown(session, id, sections.value?.sections.orEmpty())
    PersonPageContent(
        head = head,
        text = text.value,
        sections = shown,
        state = listState,
        opens = opens,
        onSeeAll = { section ->
            val title = resources.getString(R.string.person_see_all_title, section.title, head.name)
            onSeeAll(PersonSeeAll(PersonSectionRequest(head.personId, section.kind), title))
        },
        onOpenLink = { link -> if (link.opensAtOnce) uriHandler.openUri(link.url) else asking = link },
        modifier = Modifier.countsLayout("PersonPageOf"),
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

/**
 * One live read of [personId]'s page, open while the page shows, with Retry when it fails. A change of [keys] starts
 * a new read: they are what else the read depends on.
 */
@Composable
internal fun <Value> rememberPersonRead(
    session: OpenLibrary,
    personId: String,
    what: String,
    keys: List<Any?> = emptyList(),
    subscribe: suspend (Library) -> PulledSubscription<Value>,
): SettingsRead<Value> {
    val scope = rememberScreenScope()
    val read =
        remember(session, scope, personId, keys) {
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
    personId: String,
    sections: List<BridgePersonSection>,
): List<PersonSectionShown> {
    val context = LocalContext.current
    return sections.map { section ->
        key(section.kind) {
            rememberSectionShown(session, personId, section, context.sectionTitle(section.kind))
        }
    }
}

/** The words of the heading over a section. */
internal fun Context.sectionTitle(kind: BridgePersonSectionKind): String =
    when (kind) {
        BridgePersonSectionKind.Albums -> getString(R.string.search_section_albums)
        BridgePersonSectionKind.Works -> getString(R.string.search_section_works)
        BridgePersonSectionKind.Members -> getString(R.string.person_section_members)
        BridgePersonSectionKind.MemberOf -> getString(R.string.person_section_member_of)
        is BridgePersonSectionKind.Role -> creditRoleText(kind.heading)
    }

/** One section's rows, read in a window of their own, which stays open while the page shows the section. */
@Composable
private fun rememberSectionShown(
    session: OpenLibrary,
    personId: String,
    section: BridgePersonSection,
    title: String,
): PersonSectionShown {
    val store = remember(session) { session.browserPages.personSection() }
    DisposableEffect(store, personId, section.kind) {
        store.screenRows = maxOf(section.shown.toInt(), 1)
        store.activate(PersonSectionRequest(personId, section.kind))
        store.reportVisibleRange(0, maxOf(section.shown.toInt(), 1) - 1)
        onDispose { store.deactivate() }
    }
    val failure = (store.state as? ListPageState.Failed)?.error
    return PersonSectionShown(section, title, failure, store::rowAt)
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
        modifier = Modifier.graphicsLayer { alpha = strength.value }.countsLayout("PersonBarTitle"),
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
