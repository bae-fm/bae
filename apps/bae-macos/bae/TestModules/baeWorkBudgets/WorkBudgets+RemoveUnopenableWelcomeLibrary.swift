import BaeKitViews

extension WorkBudgets {
    static let removeUnopenableWelcomeLibraryTurns = TurnException(
        interaction: .removeUnopenableWelcomeLibrary,
        turns: 5,
        reason:
            "the warning closes, the unreadable row shows removal in progress, and the chooser shows the first-run actions after the list refreshes"
    )

    static let removeUnopenableWelcomeLibraryExceptions = exceptions(
        of: .removeUnopenableWelcomeLibrary,
        [
            (
                "the unreadable row and its nested progress containers change from the settings error to removal progress and back before the refreshed list arrives",
                [
                    "LibraryRow": [.body: 2],
                    "MacProgressContainer": [.body: 4],
                ]
            ),
            (
                "the chooser disables its list and Add library during removal, re-enables them at completion, and shows the first-run actions once the refreshed list is empty",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 3],
                    "MacSheetFooter": [.body: 2],
                    "MacWelcomeHome": [.body: 3],
                    "MacWelcomeLibraries": [.body: 2],
                ]
            ),
        ]
    )
}
