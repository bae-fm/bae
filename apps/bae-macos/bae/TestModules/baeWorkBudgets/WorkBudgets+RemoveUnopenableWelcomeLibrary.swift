import BaeKitViews

extension WorkBudgets {
    static let removeUnopenableWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.removeUnopenableWelcomeLibrary),
        turns: 8,
        reason:
            "the warning closes, the unreadable row shows removal in progress and then its leaving and file deletion steps, and the chooser shows the first-run actions after the list refreshes"
    )

    static let removeUnopenableWelcomeLibraryExceptions = exceptions(
        of: .welcome(.removeUnopenableWelcomeLibrary),
        [
            (
                "the unreadable row and its nested progress containers, those of its line and those of its ring, change from the settings error to removal progress, show its two steps and change back before the refreshed list arrives",
                [
                    "LibraryRow": [.body: 2],
                    "MacProgressContainer": [.body: 9],
                ]
            ),
            (
                "the chooser disables its list and Add library during removal, re-enables them at completion, and shows the first-run actions once the refreshed list is empty",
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
