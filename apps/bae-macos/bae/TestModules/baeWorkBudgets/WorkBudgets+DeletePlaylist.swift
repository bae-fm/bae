import BaeKitViews

extension WorkBudgets {
    static let deletePlaylistTurns = TurnException(
        interaction: .queueAndPlaylists(.deletePlaylist),
        turns: 3,
        reason:
            "the menu closes, the question opens and closes, and the pane swaps the page for the list as its reads answer; some runs split these steps over more turns"
    )

    static let deletePlaylistExceptions = exceptions(
        of: .queueAndPlaylists(.deletePlaylist),
        [
            (
                "the list shows again, then without the deleted playlist; the pane runs once more as the count read answers, and the list takes only whether the count is zero, so its rows stay",
                [
                    "PlaylistList": [.body: 2],
                    "MacPlaylistsList": [.body: 3],
                    "MacLibraryRowButton": [.body: 3],
                ]
            ),
            (
                "the window's controls run their bodies again as the menu and then the question open and close over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 16]
                ]
            ),
        ]
    )
}
