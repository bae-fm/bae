import BaeKitViews

extension WorkBudgets {
    static let unheartAlbumTurns = TurnException(
        interaction: .albumDetail(.unheartAlbum),
        turns: 9,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let unheartAlbumExceptions = exceptions(
        of: .albumDetail(.unheartAlbum),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 13],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                ]
            ),
        ]
    )
}
