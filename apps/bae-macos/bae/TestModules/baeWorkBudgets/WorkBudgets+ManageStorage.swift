import BaeKitViews

extension WorkBudgets {
    static let manageStorageTurns = TurnException(
        interaction: .storageAction(.manageStorage),
        turns: 6,
        reason:
            "the menu's panel lays out as it opens, and the window lays out again at each step as the menu closes and the Storage sheet opens and reads; some runs split the steps over two turns more"
    )

    static let manageStorageExceptions = exceptions(
        of: .storageAction(.manageStorage),
        [
            (
                "the band shows nothing and the file table no rows until each part's read first answers, and then the release's storage and files",
                [
                    "ReleaseStorageSheetBand": [.body: 2],
                    "ReleaseStorageSheetFiles": [.body: 2],
                ]
            )
        ]
    )
}
