import BaeKitViews

extension WorkBudgets {
    static let openPlaylistTurns = TurnException(
        interaction: .openPlaylist,
        turns: 6,
        reason:
            "the pane swaps the list for the page, and the page's head and entries each lay it out again as their reads answer"
    )

    static let openPlaylistExceptions = exceptions(
        of: .openPlaylist,
        [
            (
                "the page shows nothing, then the head and the entries as each read answers",
                [
                    "MacPlaylistPage": [.body: 2],
                    "PlaylistEntriesSection": [.body: 2],
                    "PlaylistsContent": [.body: 2],
                ]
            )
        ]
    )
}
