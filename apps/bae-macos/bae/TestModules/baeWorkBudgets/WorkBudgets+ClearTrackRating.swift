import BaeKitViews

extension WorkBudgets {
    static let clearTrackRatingTurns = TurnException(
        interaction: .albumDetail(.clearTrackRating),
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let clearTrackRatingExceptions = exceptions(
        of: .albumDetail(.clearTrackRating),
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
