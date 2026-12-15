import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumFromPageTurns = TurnException(
        interaction: .deleteAlbumFromPage,
        turns: 15,
        reason:
            "the window lays out again at each step as the alert opens and closes, the album is deleted and the grid closes the page; some runs split the steps over two turns more"
    )

    static let deleteAlbumFromPageExceptions = exceptions(
        of: .deleteAlbumFromPage,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 22],
                    "MacCheckbox": [.body: 11],
                    "MacMenuOpener": [.body: 22],
                    "MacSortCriteria": [.body: 11],
                    "MacSortPill": [.body: 11],
                    "ModalHosted": [.body: 15],
                ]
            ),
            (
                "these views run their bodies again at each step as the alert opens and closes, the album is deleted and the grid closes the page",
                [
                    "AlbumDetailView": [.body: 2],
                    "MacAlbumGrid": [.body: 4],
                ]
            ),
        ]
    )
}
