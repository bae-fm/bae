import AlbumTracks
import BaeKit

extension AlbumDetailView {
    /// The playlists a track's menu can add to, and what choosing one does.
    var trackPlaylistChoices: TrackPlaylistChoices {
        .of(
            targets: libraryProjections?.playlistAddTargets.value,
            canCreate: libraryProjections?.canCreatePlaylist.value == true,
            list: .release,
            library: library,
            uiStore: uiStore
        )
    }
}
