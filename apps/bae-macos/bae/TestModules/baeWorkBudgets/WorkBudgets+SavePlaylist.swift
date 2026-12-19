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
                "the page runs once as the sheet closes and once for the new name, and its head and the head's buttons run with it",
                [
                    "MacPlaylistPage": [.body: 2],
                    "MacPlaylistHeader": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacButton": [.body: 4],
                ]
            ),
            (
                "the entries run again as the page passes them the new head and new actions, though each shows what it showed before",
                [
                    "PlaylistEntriesSection": [.body: 2],
                    "PlaylistEntryList": [.body: 2],
                    "PlaylistEntryRow": [.body: 6],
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
