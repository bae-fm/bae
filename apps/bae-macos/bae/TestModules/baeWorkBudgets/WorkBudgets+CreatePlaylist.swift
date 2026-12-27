import BaeKitViews

extension WorkBudgets {
    static let createPlaylistTurns = TurnException(
        interaction: .queueAndPlaylists(.createPlaylist),
        turns: 4,
        reason:
            "the list shows the new playlist's row, which arrives before the create returns; then the sheet closes and the pane swaps the list for the new playlist's page, whose head and entries each lay it out again as their reads answer"
    )

    static let createPlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.createPlaylist),
        [
            // The page's head read and its entries read answer apart: the
            // first body run shows the head, the second shows the entries.
            (
                "the new page shows nothing, then the head and the entries as each read answers",
                [
                    "MacPlaylistPageContainer": [.body: 2],
                    "MacPlaylistPage": [.body: 2],
                    "PlaylistEntriesSection": [.body: 2],
                ]
            ),
            (
                "the pane shows the new playlist's row in the list, then its page as the create returns",
                [
                    "MacPlaylistsList": [.body: 2]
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
