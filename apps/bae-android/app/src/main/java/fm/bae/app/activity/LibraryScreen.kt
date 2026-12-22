package fm.bae.app.activity

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.SaveableStateHolder
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.session.BaeApp
import fm.bae.app.session.LibraryListing
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.LocalScreenKeeps
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.activity.activityProblems
import fm.bae.app.ui.library.AndroidLibraryScreenContainer
import fm.bae.app.ui.library.LibraryBrowserState
import fm.bae.app.ui.navigation.AlbumTarget
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.navigation.LocalCatalogOpens
import fm.bae.app.ui.navigation.MembersOpening
import fm.bae.app.ui.navigation.PersonOrigin
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged

@Composable
fun LibraryScreen(
    session: OpenLibrary,
    libraries: StateFlow<LibraryListing>,
    launchProblems: List<AppProblem>,
    searchRequests: Flow<Unit>,
    actions: SessionActions,
    modifier: Modifier = Modifier,
) {
    val app = LocalContext.current.applicationContext as BaeApp
    val navigator =
        remember {
            LibraryNavigator().also { made -> app.libraryStackMade { made.entries.map { it.key } } }
        }
    val browserState = remember { LibraryBrowserState() }
    val stateHolder = rememberSaveableStateHolder()
    ActivityDismissalsPruned(session.syncActivityStore, launchProblems, browserState)
    val popEntry: () -> Unit = {
        navigator.pop()?.let { stateHolder.removeState(it.key) }
    }
    // The Search shortcut lands on the searchable browser wherever the user last
    // was: unwind any pushed destination (only the browser root hosts the search
    // field), then open search. The request is read in the effect, never in this
    // composable, so that it fires once for each Search shortcut and runs nothing else.
    LaunchedEffect(Unit) {
        searchRequests.collect {
            while (navigator.entries.isNotEmpty()) popEntry()
            browserState.searchOpen = true
        }
    }
    BackHandler(enabled = navigator.entries.isNotEmpty()) { popEntry() }
    val catalogOpens = remember(navigator) { catalogOpensOf(navigator::push) }
    CompositionLocalProvider(LocalCatalogOpens provides catalogOpens) {
        LibraryScreenContent(
            session,
            libraries,
            launchProblems,
            browserState,
            navigator,
            stateHolder,
            popEntry,
            actions,
            modifier.countsLayout("LibraryScreen"),
        )
    }
}

@Composable
private fun LibraryScreenContent(
    session: OpenLibrary,
    libraries: StateFlow<LibraryListing>,
    launchProblems: List<AppProblem>,
    browserState: LibraryBrowserState,
    navigator: LibraryNavigator,
    stateHolder: SaveableStateHolder,
    popEntry: () -> Unit,
    actions: SessionActions,
    modifier: Modifier = Modifier,
) {
    when (val entry = navigator.top) {
        null -> {
            AndroidLibraryScreenContainer(
                modifier = modifier.countsLayout("LibraryScreenContent"),
                session = session,
                state = browserState,
                launchProblems = launchProblems,
                onSelectAlbum = { navigator.push(LibraryDestination.Album(AlbumTarget(it))) },
                onSelectComposer = { navigator.push(LibraryDestination.Person(it, PersonOrigin.COMPOSERS)) },
                onSelectArtist = { navigator.push(LibraryDestination.Person(it, PersonOrigin.ARTISTS)) },
                onSelectWork = { navigator.push(LibraryDestination.Work(it)) },
                onSettings = { navigator.push(LibraryDestination.Settings) },
                onLibraries = { navigator.push(LibraryDestination.Libraries) },
                onPlaylists = { navigator.push(LibraryDestination.Playlists) },
                onHistory = { navigator.push(LibraryDestination.History) },
                onAddDevice = { navigator.push(LibraryDestination.Members(MembersOpening.ADD_DEVICE)) },
                onInvite = { navigator.push(LibraryDestination.Members(MembersOpening.INVITE)) },
                onDownloads = { navigator.push(LibraryDestination.Downloads) },
                onSyncStatus = { navigator.push(LibraryDestination.Sync) },
            )
        }

        else -> {
            stateHolder.SaveableStateProvider(entry.key) {
                CompositionLocalProvider(LocalScreenKeeps provides entry.keeps) {
                    LibraryDestinationScreen(
                        modifier = modifier.countsLayout("LibraryScreenContent"),
                        session = session,
                        destination = entry.destination,
                        libraries = libraries,
                        onBack = popEntry,
                        backLabel =
                            stringResource(backLabelOf(entry.destination, atTop = navigator.entries.size == 1)),
                        onPush = navigator::push,
                        actions = actions,
                    )
                }
            }
        }
    }
}

/**
 * Keeps the Activity sheet's dismissals to the problems still listed, so a problem that leaves the
 * list and comes back shows again. It collects the store's reads in an effect, so a change to the
 * activity runs no composition.
 */
@Composable
private fun ActivityDismissalsPruned(
    store: SyncActivityStore,
    app: List<AppProblem>,
    state: LibraryBrowserState,
) {
    LaunchedEffect(store, app) {
        combine(
            store.indicator,
            store.error,
        ) { indicator, error -> activityProblems(app, indicator, error, emptySet()).listed }
            .distinctUntilChanged()
            .collect { listed -> state.activityDismissed = state.activityDismissed.intersect(listed.toSet()) }
    }
}

/** The words of the Back button of the screen over the library list: they name the list the screen opened from. */
private fun backLabelOf(
    destination: LibraryDestination,
    atTop: Boolean,
): Int {
    val person = destination as? LibraryDestination.Person
    return when {
        !atTop -> R.string.back
        person?.origin == PersonOrigin.ARTISTS -> R.string.back_to_artists
        person?.origin == PersonOrigin.COMPOSERS -> R.string.back_to_composers
        else -> R.string.back_to_library
    }
}
