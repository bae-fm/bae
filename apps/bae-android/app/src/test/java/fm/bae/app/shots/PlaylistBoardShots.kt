package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BridgeFixtures
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumPlaybackState
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.components.AndroidMenuEntry
import fm.bae.app.ui.components.AndroidMenuItemStyle
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.TrackMenuItems
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.library.PlaylistContent
import fm.bae.app.ui.library.PlaylistEntryActions
import fm.bae.app.ui.library.PlaylistOptionsMenu
import fm.bae.app.ui.library.PlaylistOwnerActions
import fm.bae.app.ui.library.deletePlaylistParts
import fm.bae.app.ui.tracks.PlaylistAddRows
import fm.bae.app.ui.tracks.SHARING_CHOICES
import fm.bae.app.ui.tracks.playlistDialogParts
import org.junit.Test
import uniffi.bae_bridge_playlists.BridgePlaylistCover
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeMemberRef

/** The shots of a playlist's page and the dialogs it opens, drawn as the boards draw them. */
class PlaylistBoardShots : BaeBoardShot() {
    private val entries =
        lateNightTracks.mapIndexed { index, track ->
            BridgeFixtures
                .playlistEntry(
                    "position-$index",
                    track.title,
                    canMoveUp = index > 0,
                    canMoveDown = index < lateNightTracks.lastIndex,
                    artist = track.artist,
                    album = track.album.title,
                    durationMs = track.durationMs,
                ).let { row ->
                    row.copy(
                        track =
                            row.track.copy(
                                display = row.track.display.copy(coverImage = PreviewData.imageRef(track.album.title)),
                            ),
                    )
                }
        }

    private val head =
        BridgeFixtures.playlistHead(
            BridgeFixtures
                .playlistSummary(
                    name = "Late night",
                    sharing = BridgeSharing.HOUSEHOLD,
                    cover =
                        BridgePlaylistCover.Grid(
                            covers =
                                listOf(
                                    "Low Tide Hours",
                                    "Copper Sky",
                                    "Small Hours",
                                    "Paper Lanterns",
                                ).map { PreviewData.imageRef(it) },
                        ),
                ).copy(
                    owner = BridgeMemberRef(member = "person-ana", name = "Ana", initials = "A", avatarVersion = null),
                ),
        )

    private val actions =
        PlaylistEntryActions(
            onPlay = {},
            track = noTrackActions,
            onRemove = {},
            onMove = { _, _, _ -> },
        )

    @Composable
    private fun Page(menuOpenFor: String? = null) {
        Covers {
            AndroidDetailScreen(
                onBack = {},
                backLabel = stringResource(R.string.back_to_library),
                nowPlayingBar = { Bar(playingLowTideHours) },
                barSubject = rememberUpdatedState(null),
                actions = { PlaylistOptionsMenu(onShuffle = {}, owner = PlaylistOwnerActions(onEdit = {}, onDelete = {})) },
            ) { listState ->
                Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                    PlaylistContent(
                        head = head,
                        entries = entries,
                        actions = actions,
                        listState = listState,
                        currentTrackId = { null },
                        menuOpenFor = menuOpenFor,
                    )
                }
            }
        }
    }

    /** A playlist's page: its picture, owner, count and who sees it, Play under them, and its tracks. */
    @Test
    fun androidPlaylistsPlaylist() = shot("android.playlists.playlist") { ScreenScene { Page() } }

    /** The Edit playlist dialog over the page, showing the playlist's name and who sees it. */
    @Test
    fun androidPlaylistsEdit() =
        shot("android.playlists.edit") {
            InPlaceDialogScene(behind = { Page() }) {
                playlistDialogParts(
                    title = stringResource(R.string.playlist_edit_title),
                    confirmLabel = stringResource(R.string.save),
                    name = { "Late night" },
                    sharing = SHARING_CHOICES.last(),
                    error = null,
                    canConfirm = { true },
                    onNameChange = {},
                    onSharingChange = {},
                    onConfirm = {},
                    onDismiss = {},
                )
            }
        }

    /** An entry's menu open over the page: Play next, Add to queue, Add to playlist… and, on the person's own, Remove. */
    @Test
    fun androidPlaylistsTrackMenu() =
        shot("android.playlists.track-menu") {
            ScreenScene {
                Box {
                    Page(menuOpenFor = entries[2].positionId)
                    OpenMenu(top = TRACK_MENU_TOP, end = ThemeSpace.related) {
                        AndroidMenuItemStyle {
                            TrackMenuItems(
                                actions.track.menu(
                                    entries[2].track,
                                    onPlay = {},
                                    removal = TrackRemoval(R.string.playlist_remove_entry) {},
                                ),
                                close = {},
                            )
                        }
                    }
                }
            }
        }

    /** The page's Playlist options menu open: Shuffle, then Edit playlist… and Delete playlist…. */
    @Test
    fun androidPlaylistsMenu() =
        shot("android.playlists.menu") {
            ScreenScene {
                Box {
                    Page()
                    OpenMenu(top = OPTIONS_MENU_TOP, end = 8.dp) {
                        AndroidMenuItemStyle {
                            AndroidMenuEntry(text = { Text(stringResource(R.string.shuffle)) }, onClick = {})
                            AndroidDivider()
                            AndroidMenuEntry(text = { Text(stringResource(R.string.playlist_edit_menu)) }, onClick = {})
                            AndroidMenuEntry(text = { Text(stringResource(R.string.playlist_delete_menu)) }, onClick = {})
                        }
                    }
                }
            }
        }

    /** The New playlist dialog over the playlists, its name typed and its sharing on the first choice. */
    @Test
    fun androidPlaylistsNewPlaylist() =
        shot("android.playlists.new-playlist") {
            InPlaceDialogScene(behind = { PlaylistsList() }) {
                playlistDialogParts(
                    title = stringResource(R.string.playlist_new),
                    confirmLabel = stringResource(R.string.playlist_create),
                    name = { "Late night" },
                    sharing = SHARING_CHOICES.first(),
                    error = null,
                    canConfirm = { true },
                    onNameChange = {},
                    onSharingChange = {},
                    onConfirm = {},
                    onDismiss = {},
                )
            }
        }

    /** The Add to playlist sheet over an album's page, with New playlist… over the person's playlists. */
    @Test
    fun androidPlaylistsAddToPlaylist() =
        shot("android.playlists.add-to-playlist") {
            // The sheet's rows draw the playlists' covers, so the scene provides them as the page behind does.
            Covers {
                SheetScene(
                    heading = AndroidSheetHeading(stringResource(R.string.playlist_add_title)),
                    behind = {
                        AlbumPage(boardAlbum(), playback = AlbumPlaybackState(playingLowTideHours.track.trackId, isPlaying = true))
                    },
                ) {
                    PlaylistAddRows(
                        targets = { boardPlaylistAddTargets },
                        loadError = { null },
                        onNew = {},
                        onAdd = {},
                    )
                }
            }
        }

    /** The confirmation bae shows before it deletes a playlist. */
    @Test
    fun androidPlaylistsDelete() =
        shot("android.playlists.delete") {
            InPlaceDialogScene(behind = { Page() }) { deletePlaylistParts("Late night", onConfirm = {}, onDismiss = {}) }
        }
}

/** Where the board draws an entry's open menu, from the top of the screen: over its row, as the row is near the foot. */
private val TRACK_MENU_TOP = 245.5.dp

/** Where the board draws the page's options menu, from the top of the screen: under the bar's ⋮. */
private val OPTIONS_MENU_TOP = 48.dp
