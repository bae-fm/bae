package fm.bae.app.ui.tracks

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.LiveValueStore
import fm.bae.app.data.PageError
import fm.bae.app.factsLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.RowIcon
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_playlists.BridgePlaylistCard

/**
 * Adding a track to a playlist from a track's menu: whether the menu offers it, and the track whose
 * sheet of playlists is open, if any. Only the sheet reads [trackId], so opening the sheet redraws
 * the sheet and not the page.
 */
class TrackPlaylistAdd(
    private val canCreate: LiveValueStore<Boolean>,
) {
    /**
     * Whether the menu offers Add to playlist: unless the read says the person can make no playlist. While the
     * read answers, or after it failed, the menu offers it, and the sheet shows the wait or the failure of its own
     * read of the playlists.
     */
    val offered: Boolean get() = offeredState.value

    // Derived, so a menu that reads it runs again when the answer changes whether it offers Add to playlist, and not
    // when the read answers that the person can make a playlist after the menu offered it.
    private val offeredState = derivedStateOf { canCreate.value != false }

    /** The track whose Add to playlist sheet is open. */
    var trackId by mutableStateOf<String?>(null)
        private set

    /** Open the sheet for [trackId]. */
    fun ask(trackId: String) {
        this.trackId = trackId
    }

    /** Close the sheet. */
    fun dismiss() {
        trackId = null
    }
}

/** The Add to playlist state of a page with tracks, which reads whether the person can make playlists. */
@Composable
internal fun rememberTrackPlaylistAdd(session: OpenLibrary): TrackPlaylistAdd {
    val canCreate = rememberCanCreatePlaylist(session)
    return remember(canCreate) { TrackPlaylistAdd(canCreate) }
}

/** The sheet of the person's playlists for the track [add] holds, with New playlist… first. */
@Composable
internal fun AndroidPlaylistsAddToPlaylist(
    session: OpenLibrary,
    add: TrackPlaylistAdd,
) {
    val trackId = add.trackId ?: return
    var creating by remember(trackId) { mutableStateOf(false) }
    val targets = session.browserPages.playlistAddTargets
    val loadFailed = stringResource(R.string.library_load_failed)
    // The sheet reads the person's own playlists while it shows.
    DisposableEffect(targets) {
        targets.activate()
        onDispose(targets::deactivate)
    }
    AndroidSheet(onDismiss = add::dismiss, heading = AndroidSheetHeading(stringResource(R.string.playlist_add_title))) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            PlaylistAddRows(
                targets = { targets.value },
                loadError = {
                    (targets.read as? LiveQueryState.Failed)?.let {
                        PageError(loadFailed, it.error, session.errors, targets::retry)
                    }
                },
                onNew = { creating = true },
                onAdd = { target ->
                    session.messages.perform(
                        "add a track to a playlist",
                        about = "track $trackId playlist ${target.id}",
                    ) {
                        session.appHandle.playlistsArea.appendPlaylistEntry(target.id, trackId)
                    }
                    add.dismiss()
                },
            )
        }
    }
    if (creating) {
        AndroidPlaylistsNewPlaylist(
            session = session,
            trackIds = listOf(trackId),
            onDismiss = { creating = false },
            onCreated = { add.dismiss() },
        )
    }
}

/**
 * The sheet's rows, also drawn by the shot of the open sheet: New playlist…, then the playlists a track can go
 * into once the targets read returns them ([targets]). Until then, the read's error ([loadError]) with Retry,
 * or a spinner. The rows read both, so a new answer redraws them and not the sheet.
 */
@Composable
fun PlaylistAddRows(
    targets: () -> List<BridgePlaylistCard>?,
    loadError: () -> PageError?,
    onNew: () -> Unit,
    onAdd: (BridgePlaylistCard) -> Unit,
) {
    AndroidRow(
        title = stringResource(R.string.playlist_new_row),
        icon = RowIcon.ADD,
        onClick = onNew,
    )
    val targets = targets()
    val loadError = loadError()
    when {
        targets != null -> {
            targets.forEach { target ->
                PlaylistCardRow(target) { onAdd(target) }
            }
        }

        loadError != null -> {
            AndroidNotice(
                error = loadError.error,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge),
                action = loadError.error.retryAction(onClick = loadError.onRetry),
            )
        }

        // The playlist query has not returned its rows yet, so the sheet shows a spinner.
        else -> {
            AndroidSpinner(
                modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group),
            )
        }
    }
}

@Composable
fun PlaylistCardRow(
    playlist: BridgePlaylistCard,
    onClick: () -> Unit,
) {
    val context = LocalContext.current
    val subtitle =
        context.factsLine(
            listOf(context.coreString(playlist.trackCount), stringResource(playlist.sharing.labelRes())),
        )
    AndroidLibraryRow(
        title = playlist.name,
        subtitle = subtitle,
        playlistCover = playlist.cover,
        onClick = onClick,
        modifier = Modifier.countsLayout("PlaylistCardRow"),
    )
}

/** The read of whether the person can make a playlist, open while the view that shows a create control is on screen. */
@Composable
fun rememberCanCreatePlaylist(session: OpenLibrary): LiveValueStore<Boolean> {
    val canCreate = session.browserPages.canCreatePlaylist
    DisposableEffect(canCreate) {
        canCreate.activate()
        onDispose(canCreate::deactivate)
    }
    return canCreate
}
