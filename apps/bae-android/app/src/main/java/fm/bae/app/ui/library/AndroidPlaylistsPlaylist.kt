package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.data.answeredMissing
import fm.bae.app.data.collectShownFor
import fm.bae.app.displayError
import fm.bae.app.factsLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidPageHead
import fm.bae.app.ui.components.HEAD_PICTURE_SIZE
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.PageDeletion
import fm.bae.app.ui.components.PageDeletionShown
import fm.bae.app.ui.components.PlaylistPicture
import fm.bae.app.ui.components.barSubject
import fm.bae.app.ui.components.rememberHeldWhileDeleting
import fm.bae.app.ui.components.rememberPageDeletion
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.tracks.labelRes
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import sh.calvin.reorderable.rememberReorderableLazyListState
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_playlists.BridgePlaylistSummary

/** A playlist's page: its header with Play, then its tracks in order. */
@Composable
fun AndroidPlaylistsPlaylist(
    session: OpenLibrary,
    playlistId: String,
    onBack: () -> Unit,
    backLabel: String,
    modifier: Modifier = Modifier,
) {
    val scope = rememberScreenScope()
    val deletion =
        rememberPageDeletion<BridgePlaylistSummary>(session.errors, "delete playlist $playlistId", scope, onBack) {
            session.appHandle.playlistsArea.deletePlaylist(playlistId)
        }
    val headQuery by
        rememberHeldWhileDeleting(deletion, session.libraryQueries.playlistHead.collectShownFor(playlistId))
    val entriesQuery by
        rememberHeldWhileDeleting(deletion, session.libraryQueries.playlistEntries.collectShownFor(playlistId))
    val head = headQuery.answer
    val entries = entriesQuery.answer
    DisposableEffect(playlistId, session) {
        session.libraryQueries.showPlaylist(playlistId)
        onDispose { session.libraryQueries.hidePlaylist(playlistId) }
    }
    val context = LocalContext.current
    val loadError =
        listOf(headQuery, entriesQuery)
            .firstNotNullOfOrNull { (it as? LiveQueryState.Failed)?.error }
            ?.let(context::displayError)
    var editing by remember { mutableStateOf(false) }
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        barSubject = rememberUpdatedState(head?.summary?.barSubject()),
        actions = { if (head != null) PlaylistBarMenu(session, head.summary, deletion) { editing = true } },
        modifier = modifier.countsLayout("AndroidPlaylistsPlaylist"),
    ) { listState ->
        PageDeletionShown(deletion) { playlist, onConfirm, onDismiss ->
            AndroidPlaylistsDelete(name = playlist.card.name, onConfirm = onConfirm, onDismiss = onDismiss)
        }
        if (editing && head != null) {
            AndroidPlaylistsEdit(session = session, playlist = head.summary, onDismiss = { editing = false })
        }
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            when {
                head != null && entries != null -> {
                    PlaylistPage(session = session, head = head, entries = entries, listState = listState)
                }

                loadError != null -> {
                    AndroidNotice(
                        error = loadError,
                        look = NoticeLook.CENTERED,
                        action = loadError.retryAction(onClick = session.libraryQueries::retryPlaylist),
                    )
                }

                // The playlist was deleted, here or on another device. Either read says so.
                headQuery.answeredMissing || entriesQuery.answeredMissing -> {
                    AndroidContentUnavailable(
                        message = stringResource(R.string.playlist_not_in_library),
                        modifier = Modifier.align(Alignment.Center).padding(ThemeSpace.page),
                    )
                }

                // The playlist is a local read; nothing shows until it lands.
                else -> {}
            }
        }
    }
}

/** The playlist's menu in the page's bar: Shuffle for everyone, and Edit and Delete when the person owns it. */
@Composable
private fun PlaylistBarMenu(
    session: OpenLibrary,
    summary: BridgePlaylistSummary,
    deletion: PageDeletion<BridgePlaylistSummary>,
    onEdit: () -> Unit,
) {
    val owner = if (summary.yours) PlaylistOwnerActions(onEdit, onDelete = { deletion.ask(summary) }) else null
    AndroidPlaylistsMenu(onShuffle = {
        session.playPlaylist(summary.card.id, null, shuffle = true)
    }, owner = owner, modifier = Modifier.countsLayout("PlaylistBarMenu"))
}

/**
 * Plays the playlist [playlistId] from [startPositionId] or its start: a play answers as an album's
 * does, in the session's snackbar.
 */
private fun OpenLibrary.playPlaylist(
    playlistId: String,
    startPositionId: String?,
    shuffle: Boolean,
) {
    messages.play("play playlist", about = playlistId) {
        appHandle.playlistsArea.playPlaylist(playlistId, startPositionId, shuffle)
    }
}

/** [head] and [entries] playing through the session: a play answers as an album's does, in the session's snackbar. */
@Composable
internal fun PlaylistPage(
    session: OpenLibrary,
    head: BridgePlaylistHead,
    entries: List<BridgePlaylistEntryRow>,
    listState: LazyListState,
) {
    val playlistId = head.summary.card.id
    val track = rememberTrackActions(session)
    // The same actions for as long as the page shows this playlist, so the rows skip.
    val actions =
        remember(session, playlistId, track) {
            PlaylistEntryActions(
                onPlay = { startPositionId -> session.playPlaylist(playlistId, startPositionId, shuffle = false) },
                track = track,
                onRemove = { positionId ->
                    session.messages.perform(
                        "remove a playlist row",
                        about = "$positionId from playlist $playlistId",
                    ) {
                        session.appHandle.playlistsArea.removePlaylistEntry(playlistId, positionId)
                    }
                },
                onMove = { positionId, place, onReturned ->
                    session.messages.perform(
                        "move a playlist row",
                        about = "$positionId to $place in playlist $playlistId",
                    ) {
                        try {
                            session.appHandle.playlistsArea.movePlaylistEntry(playlistId, positionId, place)
                        } finally {
                            onReturned()
                        }
                    }
                },
            )
        }
    PlaylistContent(
        head = head,
        entries = entries,
        listState = listState,
        actions = actions,
        modifier = Modifier.countsLayout("PlaylistPage"),
    )
}

/**
 * The playlist's header with Play, and its entries, with what each entry's menu and the
 * playlist's own buttons do as [actions] says.
 */
@Composable
fun PlaylistContent(
    head: BridgePlaylistHead,
    entries: List<BridgePlaylistEntryRow>,
    actions: PlaylistEntryActions,
    modifier: Modifier = Modifier,
    listState: LazyListState,
) {
    val summary = head.summary
    val reorder = rememberPlaylistReorder(entries, actions.onMove)
    val latestReorder by rememberUpdatedState(reorder)
    val reorderState =
        rememberReorderableLazyListState(listState) { from, to ->
            // A step of the drag moves the rows on screen only; letting go writes the one move.
            (to.key as? String)?.let { onto -> latestReorder.step(onto, down = to.index > from.index) }
        }
    LazyColumn(state = listState, modifier = modifier.fillMaxSize().countsLayout("PlaylistContent")) {
        item {
            AndroidPlaylistHeader(summary = summary, onPlay = { actions.onPlay(null) })
        }
        playlistEntries(summary, actions, reorder, reorderState)
    }
}

/**
 * A playlist page's head, stacked and centred as the album page's: its picture, then its name, its owner on a line
 * of their own and its facts, with Play across the page.
 */
@Composable
fun AndroidPlaylistHeader(
    summary: BridgePlaylistSummary,
    onPlay: () -> Unit,
) {
    val context = LocalContext.current
    Box(modifier = Modifier.padding(ThemeSpace.edge).countsLayout("AndroidPlaylistHeader")) {
        AndroidPageHead(
            title = summary.card.name,
            picture = {
                PlaylistPicture(
                    cover = summary.card.cover,
                    cornerRadius = ThemeRadius.cover,
                    modifier = Modifier.size(HEAD_PICTURE_SIZE),
                )
            },
            byline = {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
                ) {
                    Text(
                        text = summary.owner.name,
                        style = ThemeText.body.style,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Text(
                        text =
                            context.factsLine(
                                listOfNotNull(
                                    context.coreString(summary.card.trackCount),
                                    summary.headerSharing?.let { stringResource(it.labelRes()) },
                                ),
                            ),
                        style = ThemeText.fine.style,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            },
        ) {
            AndroidButton(onClick = onPlay, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.play)) }
        }
    }
}
