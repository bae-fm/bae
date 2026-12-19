import BaeKitViews

extension WorkBudgets {
    static let savePlaylistTurns = TurnException(
        interaction: .savePlaylist,
        turns: 4,
        reason: "the sheet closes and the page's head lays out the new name"
    )

    static let savePlaylistExceptions = exceptions(
        of: .savePlaylist,
        [
            (
                "the page runs once as the sheet closes and once for the new name",
                [
                    "MacPlaylistPage": [.body: 2]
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
