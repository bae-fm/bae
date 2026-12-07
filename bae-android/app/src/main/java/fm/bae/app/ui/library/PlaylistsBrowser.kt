package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.BrowserPageState
import fm.bae.app.data.ListPageState
import fm.bae.app.data.LiveValueStore
import fm.bae.app.data.PlaylistListingStore
import fm.bae.app.factsLine
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgePlaylistSummary

@Composable
internal fun rememberPlaylistListing(session: OpenLibrary): PlaylistListingStore {
    val page = session.browserPages.playlists
    DisposableEffect(page) {
        page.activate()
        onDispose(page::deactivate)
    }
    return page
}

/** The read of whether the person can make a playlist, open while the view that shows a create control is on screen. */
@Composable
internal fun rememberCanCreatePlaylist(session: OpenLibrary): LiveValueStore<Boolean> {
    val canCreate = session.browserPages.canCreatePlaylist
    DisposableEffect(canCreate) {
        canCreate.activate()
        onDispose(canCreate::deactivate)
    }
    return canCreate
}

/**
 * The Playlists view: every playlist this device holds, each opening its page, then a New playlist
 * button where the person can make one. With none, the button stands under the empty line; without
 * a profile there is no button, and the line says playlists wait for one.
 */
@Composable
internal fun PlaylistListContent(
    session: OpenLibrary,
    page: PlaylistListingStore,
    listState: LazyListState,
    onSelectPlaylist: (String) -> Unit,
) {
    val canCreatePlaylist = rememberCanCreatePlaylist(session)
    val canCreate = canCreatePlaylist.value == true
    // The view waits for the can-create read, and shows its failure in the playlists' place.
    val gated =
        remember(page, canCreatePlaylist) {
            object : BrowserPageState {
                override val state: ListPageState get() = page.stateWith(canCreatePlaylist)
            }
        }
    var creating by remember { mutableStateOf(false) }
    val newPlaylistButton: @Composable () -> Unit = {
        AndroidButton(onClick = { creating = true }, kind = ButtonKind.TONAL) {
            Text(stringResource(R.string.playlist_new))
        }
    }
    LibraryPageContent(
        session = session,
        page = gated,
        emptyMessage =
            stringResource(
                if (canCreate) R.string.library_empty_playlists else R.string.library_empty_playlists_without_profile,
            ),
        emptyAction = if (canCreate) newPlaylistButton else null,
        modifier = Modifier.countsLayout("PlaylistListContent"),
    ) {
        PlaylistRows(
            playlists = page.playlists.orEmpty(),
            listState = listState,
            onSelectPlaylist = onSelectPlaylist,
            newPlaylistButton = if (canCreate) newPlaylistButton else null,
        )
    }
    if (creating) {
        NewPlaylistDialog(session = session, onDismiss = { creating = false }, onCreated = onSelectPlaylist)
    }
}

/** The playlists, each opening its page, then [newPlaylistButton] where the person can make one. */
@Composable
internal fun PlaylistRows(
    playlists: List<BridgePlaylistSummary>,
    listState: LazyListState,
    onSelectPlaylist: (String) -> Unit,
    newPlaylistButton: (@Composable () -> Unit)?,
) {
    val context = LocalContext.current
    LazyColumn(state = listState, modifier = Modifier.fillMaxSize().countsLayout("PlaylistRows")) {
        items(playlists, key = { it.id }) { playlist ->
            AndroidLibraryRow(
                title = playlist.name,
                subtitle =
                    context.factsLine(
                        listOf(
                            context.coreString(playlist.trackCount),
                            stringResource(playlist.sharing.labelRes()),
                        ),
                    ),
                playlistCover = playlist.cover,
                onClick = { onSelectPlaylist(playlist.id) },
            )
        }
        if (newPlaylistButton != null) {
            item {
                Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)) {
                    newPlaylistButton()
                }
            }
        }
    }
}
