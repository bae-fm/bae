import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromHistoryMenuTurns = TurnException(
        interaction: .openAlbumFromHistoryMenu,
        turns: 10,
        reason:
            "the window lays out as the menu closes, after selection and again when the page is ready, and the decoded cover updates its layout; one pass fewer in some runs, as the menu closes"
    )

    static let openAlbumFromHistoryMenuExceptions = exceptions(
        of: .openAlbumFromHistoryMenu,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the grid runs its body again at each step as the page's answers arrive one at a time",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
            (
                "the pane's plays run their body again as the album opens beside them",
                [
                    "HistoryPlays": [.body: 4]
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 9],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 9],
                ]
            ),
        ]
    )
}
