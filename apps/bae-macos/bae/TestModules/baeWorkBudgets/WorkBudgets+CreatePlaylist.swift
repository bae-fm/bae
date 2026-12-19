import BaeKitViews

extension WorkBudgets {
    static let createPlaylistTurns = TurnException(
        interaction: .createPlaylist,
        turns: 7,
        reason:
            "the sheet closes, and the pane swaps the list for the new playlist's page, whose head and entries each lay it out again as their reads answer"
    )

    static let createPlaylistExceptions = exceptions(
        of: .createPlaylist,
        [
            (
                "the new page shows nothing, then the head and the entries as each read answers",
                [
                    "MacPlaylistPage": [.body: 2],
                    "PlaylistEntriesSection": [.body: 2],
                    "PlaylistsContent": [.body: 2],
                ]
            ),
            (
                "the window's controls run their bodies again as a sheet closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
        ]
    )
}
