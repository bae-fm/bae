import BaeKitViews

extension WorkBudgets {
    static let dropTracksOnPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.dropTracksOnPlaylist),
        [
            (
                "the row draws its drop mark as the drag holds over it, takes it off as it is let go, and draws its new track count as the write returns",
                [
                    "MacLibraryRow": [.body: 3],
                    "MacLibraryRowButton": [.body: 3],
                    "PlaylistListEntry": [.body: 3],
                ]
            )
        ]
    )
}
