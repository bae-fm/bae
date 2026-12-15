import BaeKitViews

extension WorkBudgets {
    static let saveTrackAsTurns = TurnException(
        interaction: .saveTrackAs,
        turns: 11,
        reason:
            "the window lays out again at each step as the menu closes and the save panel opens and closes; some runs split the steps over two turns more"
    )

    static let saveTrackAsExceptions = exceptions(
        of: .saveTrackAs,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 16],
                    "MacCheckbox": [.body: 8],
                    "MacMenuOpener": [.body: 16],
                    "MacSortCriteria": [.body: 8],
                    "MacSortPill": [.body: 8],
                    "ModalHosted": [.body: 12],
                ]
            )
        ]
    )
}
