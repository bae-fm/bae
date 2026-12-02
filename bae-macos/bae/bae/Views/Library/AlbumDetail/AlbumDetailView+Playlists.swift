import BaeKit

extension TrackPlaylistChoices {
    /// The playlists a track's menu can add to, from `listing`, and what
    /// choosing one does: it adds the tracks to the end of the playlist, or
    /// starts a playlist with them. When a write fails, `uiStore` shows the
    /// error.
    static func of(
        listing: BridgePlaylistListing?,
        library: Library,
        uiStore: UiStore
    ) -> TrackPlaylistChoices {
        TrackPlaylistChoices(
            listing: listing,
            onAdd: { trackIds, playlistId in
                addToPlaylist(
                    trackIds: trackIds,
                    playlistId: playlistId,
                    library: library,
                    uiStore: uiStore
                )
            },
            onNewPlaylist: { trackIds in
                uiStore.presentNewPlaylist(pickedTrackIds: trackIds)
            }
        )
    }

    /// Add the picked `trackIds` to the end of the playlist `playlistId`, in
    /// their release's order; if the write fails, `uiStore` shows the error
    /// and no tracks are added.
    private static func addToPlaylist(
        trackIds: [String],
        playlistId: String,
        library: Library,
        uiStore: UiStore
    ) {
        // The write is the person's change to the playlist, so it finishes
        // even after the list closes; nothing holds the task.
        Task {
            do {
                try await library.playlistWrites.appendPicked(
                    playlistId,
                    trackIds
                )
            }
            catch {
                await uiStore.showError(error)
            }
        }
    }
}

extension AlbumDetailView {
    /// The playlists a track's menu can add to, and what choosing one does.
    var trackPlaylistChoices: TrackPlaylistChoices {
        .of(
            listing: libraryProjections?.playlists.value,
            library: library,
            uiStore: uiStore
        )
    }
}
