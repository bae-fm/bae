import BaeKitViews

extension WorkBudgets {
    static let deleteWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.deleteWelcomeLibrary),
        turns: 5,
        reason:
            "the confirmation closes, the row shows deletion in progress, and the chooser shows the first-run actions after the list refreshes"
    )

    static let deleteWelcomeLibraryExceptions = exceptions(
        of: .welcome(.deleteWelcomeLibrary),
        [
            (
                "the row replaces its menu with progress during deletion and restores it before the refreshed list arrives",
                ["LibraryRow": [.body: 2]]
            ),
            (
                "the chooser disables its list and Add library during deletion, re-enables them at completion, and shows the first-run actions once the refreshed list is empty",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 3],
                    "MacSheetFooter": [.body: 2],
                    "MacWelcomeHome": [.body: 3],
                    "MacWelcomeLibraryList": [.body: 2],
                ]
            ),
        ]
    )
}
