import BaeKitViews

/// The exceptions to the default budgets for `.deletePlaylist`.
extension WorkBudgets {
    static let deletePlaylistTurns = TurnException(
        interaction: .deletePlaylist,
        turns: 5,
        reason:
            "Delete sends the delete, the page's reads answer that the playlist is gone, and the page goes back to Playlists, each laying the window out in a turn of its own"
    )

    static let deletePlaylistExceptions: [Exception] = exceptions(
        of: .deletePlaylist,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 2],
                    "PlaylistScreen": [.body: 2],
                ]
            ),
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "LiveReadContainer": [.body: 8]
                ]
            ),
        ]
    )
}
