import BaeKitViews

extension WorkBudgets {
    static let addPickedToPlaylistTurns = TurnException(
        interaction: .albumDetail(.addPickedToPlaylist),
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes and the write adds to the playlist; some runs split the steps over two turns more"
    )

    static let addPickedToPlaylistExceptions = exceptions(
        of: .albumDetail(.addPickedToPlaylist),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 9],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            )
        ]
    )
}
