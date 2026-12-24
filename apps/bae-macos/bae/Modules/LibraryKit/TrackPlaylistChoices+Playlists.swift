import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices

extension TrackPlaylistChoices {
    /// The playlists a track's menu can add to, from the library's reads, and what
    /// choosing one does: it adds the tracks picked in `list` to the end of
    /// the playlist, or starts a playlist with them. When a write fails,
    /// `uiStore` shows the error.
    @MainActor
    public static func of(
        projections: LibraryProjectionStore?,
        list: BridgeTrackList,
        library: Library,
        uiStore: UiStore
    ) -> TrackPlaylistChoices {
        TrackPlaylistChoices(
            targets: projections?.playlistAddTargets.value,
            targetsEmpty: projections?.playlistAddTargetsEmpty.value,
            canCreate: projections?.canCreatePlaylist.value == true,
            onAdd: { trackIds, playlistId in
                addToPlaylist(
                    trackIds: trackIds,
                    from: list,
                    playlistId: playlistId,
                    library: library,
                    uiStore: uiStore
                )
            },
            onNewPlaylist: { trackIds in
                uiStore.presentNewPlaylist(
                    NewPlaylistSheetState(
                        picked: DraggedTracks(list: list, trackIds: trackIds)
                    )
                )
            }
        )
    }

    /// Add the `trackIds` picked in `list` to the end of the playlist
    /// `playlistId`, in the order the list shows them; if the write fails,
    /// `uiStore` shows the error and no tracks are added.
    private static func addToPlaylist(
        trackIds: [String],
        from list: BridgeTrackList,
        playlistId: String,
        library: Library,
        uiStore: UiStore
    ) {
        // The write is the person's change to the playlist, so it finishes
        // even after the list closes; nothing holds the task.
        UnansweredCommand.task(counting: library.unanswered) {
            do {
                try await library.playlistWrites.appendPicked(
                    playlistId,
                    list,
                    trackIds
                )
            }
            catch {
                await uiStore.showError(error)
            }
        }
    }
}
