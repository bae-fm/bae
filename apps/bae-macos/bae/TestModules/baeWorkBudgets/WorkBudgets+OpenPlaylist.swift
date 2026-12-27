import BaeKitViews

extension WorkBudgets {
    static let openPlaylistTurns = TurnException(
        interaction: .queueAndPlaylists(.openPlaylist),
        turns: 3,
        reason:
            "the pane swaps the list for the page, and the page's head and entries each lay it out again as their reads answer"
    )

    static let openPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.openPlaylist),
        [
            // The page's head read and its entries read answer apart: the
            // first body run shows the head, the second shows the entries.
            (
                "the page shows nothing, then the head and the entries as each read answers",
                [
                    "MacPlaylistPageContainer": [.body: 2],
                    "MacPlaylistPage": [.body: 2],
                    "PlaylistEntriesSection": [.body: 2],
                ]
            )
        ]
    )
}
