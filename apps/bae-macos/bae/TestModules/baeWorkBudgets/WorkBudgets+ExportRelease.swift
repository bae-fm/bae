import BaeKitViews

extension WorkBudgets {
    static let exportReleaseTurns = TurnException(
        interaction: .exportRelease,
        turns: 5,
        reason:
            "the window lays out again at each step as the menu closes and the app asks for a folder, which the test answers at once; some runs split the steps over a turn more"
    )

    static let exportReleaseExceptions = exceptions(
        of: .exportRelease,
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
