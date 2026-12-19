import BaeKitViews

extension WorkBudgets {
    static let deletePlaylistTurns = TurnException(
        interaction: .deletePlaylist,
        turns: 9,
        reason:
            "the menu closes, the question opens and closes, and the pane swaps the page for the list as its reads answer; some runs split these steps over more turns"
    )

    static let deletePlaylistExceptions = exceptions(
        of: .deletePlaylist,
        [
            (
                "the list shows again, then without the deleted playlist, then with the count the count read gives",
                [
                    "PlaylistList": [.body: 3],
                    "PlaylistsContent": [.body: 3],
                    "MacLibraryRowButton": [.body: 7],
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
