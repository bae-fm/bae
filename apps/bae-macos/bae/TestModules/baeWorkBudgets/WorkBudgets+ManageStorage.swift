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
                "the band shows nothing and the file table no rows until each part's read first answers, and then the release's storage and files",
                [
                    "ReleaseStorageSheetBand": [.body: 2],
                    "ReleaseStorageSheetFiles": [.body: 2],
                ]
            ),
        ]
    )
}
