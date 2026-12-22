package fm.bae.app.ui.library

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.ActivityProblemId
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.activity.AndroidActivityButton
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeArtistSortField
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_albums.BridgeComposerSortField
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField

private val DEFAULT_ALBUM_SORT =
    BridgeSortCriterion(BridgeSortField.DATE_ADDED, BridgeSortDirection.DESCENDING)
private val DEFAULT_COMPOSER_SORT =
    BridgeComposerSortCriterion(BridgeComposerSortField.NAME, BridgeSortDirection.ASCENDING)
private val DEFAULT_ARTIST_SORT =
    BridgeArtistSortCriterion(BridgeArtistSortField.NAME, BridgeSortDirection.ASCENDING)

/**
 * Browser chrome state: the view, its sort, search, which header menu is open,
 * and each view's scroll. Owned above the stack in [fm.bae.app.activity.LibraryScreen] so they
 * survive while a pushed destination hides the browser.
 */
@Stable
class LibraryBrowserState {
    var searchOpen by mutableStateOf(false)
    var searchQuery by mutableStateOf("")
    var mode by mutableStateOf(LibraryBrowserMode.ALBUMS)

    // A state for each menu, so that a change to one menu runs no other menu's composables again. Only [open] and
    // [closeMenu] write them, so at most one is true.
    private val menusOpen = LibraryHeaderMenu.entries.associateWith { mutableStateOf(false) }
    var sortCriterion by mutableStateOf(DEFAULT_ALBUM_SORT)
    var groupAlbumsByArtist by mutableStateOf(false)
    var composerSortCriterion by mutableStateOf(DEFAULT_COMPOSER_SORT)
    var artistSortCriterion by mutableStateOf(DEFAULT_ARTIST_SORT)

    /** The problems the person took out of the Activity sheet; they show again if they leave the list and return. */
    var activityDismissed by mutableStateOf(emptySet<ActivityProblemId>())
    val gridState = LazyGridState()
    val artistListState = LazyListState()
    val composerListState = LazyListState()

    /**
     * Whether [menu] is the header's open menu, as a state for its
     * [AndroidMenu][fm.bae.app.ui.components.AndroidMenu].
     */
    fun openState(menu: LibraryHeaderMenu): State<Boolean> = menusOpen.getValue(menu)

    /** Opens [menu], which closes any other. */
    fun open(menu: LibraryHeaderMenu) {
        menusOpen.forEach { (each, open) -> open.value = each == menu }
    }

    fun closeMenu() {
        menusOpen.values.forEach { it.value = false }
    }

    fun closeSearch() {
        searchOpen = false
        searchQuery = ""
    }
}

/** The library's screen reading [session]: the browser [state] over what the session holds. */
@Composable
fun AndroidLibraryScreenContainer(
    session: OpenLibrary,
    state: LibraryBrowserState,
    launchProblems: List<AppProblem>,
    onSelectAlbum: (String) -> Unit,
    onSelectComposer: (String) -> Unit,
    onSelectArtist: (String) -> Unit,
    onSelectWork: (String) -> Unit,
    onSettings: () -> Unit,
    onLibraries: () -> Unit,
    onPlaylists: () -> Unit,
    onHistory: () -> Unit,
    onAddDevice: () -> Unit,
    onInvite: () -> Unit,
    onDownloads: () -> Unit,
    modifier: Modifier = Modifier,
    onSyncStatus: () -> Unit,
) {
    AndroidLibraryScreen(
        state = state,
        onShuffleLibrary = {
            session.messages.play("play the library shuffled") { session.appHandle.playbackArea.playLibraryShuffled() }
        },
        onLibraries = onLibraries,
        person = {
            AndroidLibraryAvatarMenuContainer(
                state = state,
                person = session.person,
                onAddDevice = onAddDevice,
                onInvite = onInvite,
                onPlaylists = onPlaylists,
                onHistory = onHistory,
                onSettings = onSettings,
            )
        },
        syncActivity = {
            AndroidActivityButton(
                store = session.syncActivityStore,
                app = launchProblems,
                dismissed = state.activityDismissed,
                onDismissProblem = { state.activityDismissed += it },
                onOpenSettings = onSyncStatus,
                onOpenDownloads = onDownloads,
                onSetDownloadsPaused = { paused ->
                    session.messages.perform("pause or resume downloads") {
                        session.appHandle.transfersArea.setDownloadsPaused(paused)
                    }
                },
            )
        },
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        modifier = modifier.countsLayout("AndroidLibraryScreenContainer"),
    ) { modifier ->
        LibraryBrowserContent(
            modifier = modifier,
            session = session,
            state = state,
            onSelectAlbum = onSelectAlbum,
            onSelectComposer = onSelectComposer,
            onSelectArtist = onSelectArtist,
            onSelectWork = onSelectWork,
        )
    }
}

/**
 * The library's screen: its header, or the search bar when search is open, over the [content] (given
 * the room that is left), then the [nowPlayingBar]. [syncActivity] fills the header's place for the
 * Activity button, and [person] its place for the person's picture and menu.
 */
@Composable
fun AndroidLibraryScreen(
    state: LibraryBrowserState,
    onShuffleLibrary: () -> Unit,
    onLibraries: () -> Unit,
    person: @Composable () -> Unit,
    syncActivity: @Composable () -> Unit,
    nowPlayingBar: @Composable () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable (Modifier) -> Unit,
) {
    BackHandler(enabled = state.searchOpen) { state.closeSearch() }
    Column(modifier = modifier.fillMaxSize().countsLayout("AndroidLibraryScreen")) {
        if (state.searchOpen) {
            AndroidSearchBar(
                query = state.searchQuery,
                onQueryChange = { state.searchQuery = it },
                onClose = state::closeSearch,
            )
        } else {
            val collapse = rememberHeadingCollapse(state)
            AndroidLibraryHeader(
                state = state,
                collapse = { collapse.value },
                onShuffleLibrary = onShuffleLibrary,
                onLibraries = onLibraries,
                syncActivity = syncActivity,
                person = person,
            )
        }
        content(Modifier.fillMaxWidth().weight(1f))
        nowPlayingBar()
    }
}

/** The heading's collapse, following the scroll of the view on screen. */
@Composable
private fun rememberHeadingCollapse(state: LibraryBrowserState): State<Float> =
    when (state.mode) {
        LibraryBrowserMode.ALBUMS -> rememberHeadingCollapse(state.gridState)
        LibraryBrowserMode.ARTISTS -> rememberHeadingCollapse(state.artistListState)
        LibraryBrowserMode.COMPOSERS -> rememberHeadingCollapse(state.composerListState)
    }

@Composable
private fun LibraryBrowserContent(
    modifier: Modifier,
    session: OpenLibrary,
    state: LibraryBrowserState,
    onSelectAlbum: (String) -> Unit,
    onSelectComposer: (String) -> Unit,
    onSelectArtist: (String) -> Unit,
    onSelectWork: (String) -> Unit,
) {
    Box(modifier = modifier.countsLayout("LibraryBrowserContent")) {
        if (state.searchQuery.isNotBlank()) {
            AndroidSearchResults(
                session = session,
                query = state.searchQuery,
                onSelectAlbum = onSelectAlbum,
                onSelectArtist = onSelectArtist,
                onSelectComposer = onSelectComposer,
                onSelectWork = onSelectWork,
            )
        } else {
            when (state.mode) {
                LibraryBrowserMode.ALBUMS -> {
                    AndroidLibraryAlbums(
                        session = session,
                        sortCriterion = state.sortCriterion,
                        groupByArtist = state.groupAlbumsByArtist,
                        gridState = state.gridState,
                        onSelectAlbum = onSelectAlbum,
                        onSelectArtist = onSelectArtist,
                    )
                }

                LibraryBrowserMode.ARTISTS -> {
                    AndroidLibraryArtists(
                        session = session,
                        sortCriterion = state.artistSortCriterion,
                        listState = state.artistListState,
                        onSelectArtist = onSelectArtist,
                    )
                }

                LibraryBrowserMode.COMPOSERS -> {
                    AndroidLibraryComposers(
                        session = session,
                        sortCriterion = state.composerSortCriterion,
                        listState = state.composerListState,
                        onSelectComposer = onSelectComposer,
                    )
                }
            }
        }
    }
}

@Composable
private fun AndroidLibraryAlbums(
    session: OpenLibrary,
    sortCriterion: BridgeSortCriterion,
    groupByArtist: Boolean,
    gridState: LazyGridState,
    onSelectAlbum: (String) -> Unit,
    onSelectArtist: (String) -> Unit,
) {
    val page =
        rememberLibraryPage(
            session = session,
            sortCriterion = sortCriterion,
            groupByArtist = groupByArtist,
            gridState = gridState,
        )
    AndroidAlbumGridContainer(
        session = session,
        page = page,
        gridState = gridState,
        onSelectAlbum = onSelectAlbum,
        onSelectArtist = onSelectArtist,
        modifier = Modifier.countsLayout("AndroidLibraryAlbums"),
    )
}

@Composable
private fun AndroidLibraryComposers(
    session: OpenLibrary,
    sortCriterion: BridgeComposerSortCriterion,
    listState: LazyListState,
    onSelectComposer: (String) -> Unit,
) {
    val page =
        rememberComposerPage(
            session = session,
            sortCriterion = sortCriterion,
        )
    ComposerListContent(
        session = session,
        page = page,
        listState = listState,
        onSelectComposer = onSelectComposer,
        modifier = Modifier.countsLayout("AndroidLibraryComposers"),
    )
}

@Composable
private fun AndroidLibraryArtists(
    session: OpenLibrary,
    sortCriterion: BridgeArtistSortCriterion,
    listState: LazyListState,
    onSelectArtist: (String) -> Unit,
) {
    val page =
        rememberArtistPage(
            session = session,
            sortCriterion = sortCriterion,
        )
    ArtistListContent(
        session = session,
        page = page,
        listState = listState,
        onSelectArtist = onSelectArtist,
        modifier = Modifier.countsLayout("AndroidLibraryArtists"),
    )
}
