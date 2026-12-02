import BaeKit

extension AlbumDetailView {
    /// The playlists a track's menu can add to, and what choosing one does.
    var trackPlaylistChoices: TrackPlaylistChoices {
        .of(
            listing: libraryProjections?.playlists.value,
            list: .release,
            library: library,
            uiStore: uiStore
        )
    }
}
