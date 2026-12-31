package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.data.Library
import fm.bae.app.data.ListPageState
import fm.bae.app.data.LiveValue
import fm.bae.app.data.PersonSectionEnd
import fm.bae.app.data.PersonSectionPageStore
import fm.bae.app.data.PersonSectionRequest
import fm.bae.app.data.PersonSectionSource
import fm.bae.app.data.Shown
import fm.bae.app.data.answer
import fm.bae.app.data.collectShownFor
import fm.bae.app.data.source
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.rememberPageLinks
import fm.bae.app.ui.navigation.PersonSeeAll
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberKept
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.PulledSubscription
import uniffi.bae_bridge_people.BridgeListedSection
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonListing
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgeWebLink
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

/**
 * A person's page: an artist's, a composer's or any credited person's. The bar shows the person's small picture and
 * name as the header scrolls under it; [onSeeAll] opens a section's whole list.
 */
@Composable
fun AndroidLibraryPerson(
    session: OpenLibrary,
    personId: String,
    onBack: () -> Unit,
    backLabel: String,
    opens: PersonOpens,
    modifier: Modifier = Modifier,
    onSeeAll: (PersonSeeAll) -> Unit,
) {
    val query by session.libraryQueries.person.collectShownFor(personId)
    DisposableEffect(personId, session) {
        val page = session.library.openPersonPage(personId)
        session.libraryQueries.person.activate(personId)
        onDispose {
            session.libraryQueries.person.deactivate(personId)
            page.close()
        }
    }
    val head = query.answer
    var task by remember(personId) { mutableStateOf<ArtistTask>(ArtistTask.None) }
    if (head != null && task == ArtistTask.Editing) {
        AndroidLibraryPersonEditContainer(
            session = session,
            head = head,
            onClose = { task = ArtistTask.None },
            modifier = modifier.countsLayout("AndroidLibraryPerson"),
        )
        return
    }
    if (head != null && task == ArtistTask.PickingMerge) {
        PersonMergeScreen(
            session = session,
            person = head,
            onPick = { task = ArtistTask.ConfirmingMerge(it) },
            onBack = { task = ArtistTask.None },
            modifier = modifier.countsLayout("AndroidLibraryPerson"),
        )
        return
    }
    AndroidDetailScreen(
        modifier = modifier.countsLayout("AndroidLibraryPerson"),
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        barSubject = rememberUpdatedState(head?.let { BarSubject(it.name, BarPicture.Round(it.picture)) }),
        actions = {
            if (head != null) {
                ArtistOptionsMenu(
                    onEdit = { task = ArtistTask.Editing },
                    onMerge = { task = ArtistTask.PickingMerge },
                )
            }
        },
    ) { listState ->
        if (head != null) PersonTaskDialogs(session, head, task, onDone = { task = ArtistTask.None })
        DetailAnswer(
            query = query,
            loadFailed = R.string.person_load_failed,
            notFound = R.string.person_not_in_library,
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
                    session.messages.perform("merge artist", about = "${person.personId} with $otherId") {
                        session.appHandle.peopleArea.mergePeople(person.personId, otherId, kept)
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
    val pageLinks = rememberPageLinks(head.personId)
    var asking by remember(head.personId) { mutableStateOf<BridgeWebLink?>(null) }
    var showsPictures by remember(head.personId) { mutableStateOf(false) }
    val id = head.personId
    val name = head.name
    val listing =
        rememberPersonRead(session, id, "a person's sections", keptWithScreen = true) { it.personListing(id) }
    val deviceLanguage = LocalConfiguration.current.locales[0].toLanguageTag()
    val text =
        rememberPersonRead(session, id, "a person's text", listOf(deviceLanguage), keptWithScreen = true) {
            it.personShownText(id, deviceLanguage)
        }
    // Derived, so that the page runs again only when a read fails: the answers go to the list, which reads them.
    val failure by remember(listing, text) {
        derivedStateOf { listOf(listing, text).firstNotNullOfOrNull { it.state as? LiveValue.Failed } }
    }
    failure?.let { failed ->
        ReadFailure(error = failed.error, onRetry = {
            listOf(listing, text).forEach { it.watch() }
        }, modifier = Modifier.countsLayout("PersonPageOf"))
        return
    }
    val notice = remember(listing) { derivedStateOf { listing.value?.notice } }
    // What the page draws of its text, so that a text with neither a bio nor links runs nothing as it answers.
    val bio = remember(text) { derivedStateOf { text.value?.bio } }
    val discogsPage = remember(text) { derivedStateOf { text.value?.discogsPage } }
    val links = remember(text) { derivedStateOf { text.value?.links } }
    AndroidPersonPage(
        head = head,
        bio = bio,
        discogsPage = discogsPage,
        links = links,
        notice = notice,
        sections = rememberSectionsShown(session, id, listing),
        state = listState,
        opens = opens,
        // Takes the id and the name alone, so that the headings are skipped as the rest of the head changes.
        onSeeAll = { section ->
            val title = resources.getString(R.string.person_see_all_title, section.title, name)
            onSeeAll(PersonSeeAll(PersonSectionRequest(id, section.kind), title))
        },
        onOpenLink = { link -> if (link.opensAtOnce) pageLinks.open(link.url) else asking = link },
        onOpenPictures = { showsPictures = true },
        linkFailure = { url -> pageLinks.failure(url) },
        modifier = Modifier.countsLayout("PersonPageOf"),
    )
    if (showsPictures) PersonPicturesOpen(session, id, name, onDismiss = { showsPictures = false })
    asking?.let { link -> OpenLinkShown(link, onOpen = { pageLinks.open(it) }, onDismiss = { asking = null }) }
}

/** The dialog that asks before [link] opens; Open closes it and then hands the link's address to [onOpen]. */
@Composable
private fun OpenLinkShown(
    link: BridgeWebLink,
    onOpen: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts =
            openLinkParts(
                url = link.url,
                onOpen = {
                    onDismiss()
                    onOpen(link.url)
                },
                onDismiss = onDismiss,
            ),
    )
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
    keptWithScreen: Boolean = false,
    subscribe: suspend (Library) -> PulledSubscription<Value>,
): SettingsRead<Value> {
    val scope = rememberScreenScope()
    // The page's own reads show their last answers when a screen that covered the page leaves. An editor or a
    // dialog opens its reads afresh, so that its draft starts from no earlier answer.
    val kept =
        if (keptWithScreen) {
            rememberKept(session, what, personId, keys) { mutableStateOf<Shown<Unit, Value>?>(null) }
        } else {
            remember(session, personId, keys) { mutableStateOf<Shown<Unit, Value>?>(null) }
        }
    val read =
        remember(session, scope, kept) {
            SettingsRead(what, session.errors, scope, kept) { subscribe(session.library) }
        }
    DisposableEffect(read) {
        read.watch()
        onDispose { read.stop() }
    }
    return read
}

/**
 * The sections [listing] lists, each with the read of its rows, open while the page shows them. The list stays the
 * same one while its sections do, so that the page is skipped as another of its reads answers.
 */
@Composable
private fun rememberSectionsShown(
    session: OpenLibrary,
    personId: String,
    listing: SettingsRead<BridgePersonListing>,
): List<PersonSectionShown> {
    val context = LocalContext.current
    // Derived with a structural policy, so that the page runs again for the listing only when its sections change.
    val sections by
        remember(listing) { derivedStateOf(structuralEqualityPolicy()) { listing.value?.sections.orEmpty() } }
    val shown =
        sections.map { section ->
            key(section.kind) {
                rememberSectionShown(session, personId, section, context.sectionTitle(section.kind))
            }
        }
    return remember(shown) { shown }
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
    section: BridgeListedSection,
    title: String,
): PersonSectionShown {
    val store = rememberKept(session, personId, section.kind) { session.browserPages.personSection() }
    DisposableEffect(store, personId, section.kind) {
        store.screenRows = maxOf(section.shown.toInt(), 1)
        store.activate(PersonSectionRequest(personId, section.kind))
        store.reportRowsOnScreen(
            BridgeRowsOnScreen(0uL, maxOf(section.shown.toULong(), 1uL) - 1uL, keepsTopRow = false),
        )
        onDispose { store.deactivate() }
    }
    // Derived, so that the page runs again only for a failure: the store's count and rows answer into the list's items.
    val failure by remember(store) { derivedStateOf { (store.state as? ListPageState.Failed)?.error } }
    // Derived, so that the list's items run again only when the number of places changes, not at each answer. The
    // policy is what keeps an equal number from counting as a change to the list, whose content is derived from it.
    val positions =
        remember(store, section) { derivedStateOf(structuralEqualityPolicy()) { store.positionsLaidOut(section) } }
    // A membership section's notice arrives with its rows; the listing says where the notice of another leads. Derived
    // with the same policy, so that the list's items run again only when the notice comes, goes or leads elsewhere.
    val discogsPage =
        remember(store, section) {
            derivedStateOf(structuralEqualityPolicy()) {
                if (section.kind.source is PersonSectionSource.Membership) {
                    (store.sectionEnd as? PersonSectionEnd.Members)?.discogs?.personPage
                } else {
                    section.discogsPage
                }
            }
        }
    // Kept while the section is the same, so that its heading does not run again as the page's other reads answer.
    return remember(store, section, title, failure) {
        PersonSectionShown(section, title, failure, store::rowAt, positions::value, discogsPage::value)
    }
}

/**
 * How many positions the page lays out of [section], whose rows this store reads: where the delivery of the rows says
 * the section ends, an album, role or membership section cut at `most`. Until the rows arrive, it is the section's
 * `shown`.
 */
private fun PersonSectionPageStore.positionsLaidOut(section: BridgeListedSection): Int =
    when (val end = sectionEnd) {
        null -> section.shown.toInt()
        is PersonSectionEnd.Shown -> end.rows
        is PersonSectionEnd.Listed -> minOf(end.rows, section.most.toInt())
        is PersonSectionEnd.Members -> minOf(end.rows, section.most.toInt())
    }

/** What the question a link to another site asks first says and offers: where the link goes, with Cancel and Open. */
@Composable
fun openLinkParts(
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
