import BaeKitViews

extension WorkBudgets {
    static let manageStorageTurns = TurnException(
        interaction: .manageStorage,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes and the Storage sheet opens and reads; some runs split the steps over two turns more"
    )

    static let manageStorageExceptions = exceptions(
        of: .manageStorage,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 21],
                    "MacCheckbox": [.body: 9],
                    "MacMenuOpener": [.body: 18],
                    "MacSortCriteria": [.body: 9],
                    "MacSortPill": [.body: 9],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the Storage sheet opens and reads",
                [
                    "MacEyebrow": [.body: 3],
                    "MacModalHeader": [.body: 3],
                    "ReleaseStorageSheet": [.body: 3],
                ]
            ),
            (
                "the first open of the sheet in a launch runs one button face's body again as the sheet's reads answer; an open after the release's reads answered once in the launch counts 3",
                [
                    "SecondaryButtonStyle.Face": [.body: 4]
                ]
            ),
            (
                "these views run their bodies again at each step as the page's answers arrive one at a time; a ceiling: the highest of the runs, whose counts differ",
                [
                    "MacStorageBand": [.body: 2],
                    "MacStorageState": [.body: 2],
                ]
            ),
        ]
    )
}
