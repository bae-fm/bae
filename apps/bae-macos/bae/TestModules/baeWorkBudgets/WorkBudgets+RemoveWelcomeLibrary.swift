import BaeKitViews

extension WorkBudgets {
    static let removeWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.removeWelcomeLibrary),
        turns: 7,
        reason:
            "the alert closes, the row switches to the removal step, and the chooser refreshes its list after re-enabling the other row"
    )

    static let removeWelcomeLibraryExceptions = exceptions(
        of: .welcome(.removeWelcomeLibrary),
        [
            (
                "the chooser disables and re-enables the other row and Add library, then removes the finished row when the listing refreshes",
                [
                    "MacButton": [.body: 7],
                    "MacIconButton": [.body: 4],
                    "MacMenuOpener": [.body: 7],
                    "MacMoreMenu": [.body: 4],
                    "MacSheetFooter": [.body: 3],
                    "MacWelcomeHome": [.body: 3],
                    "MacWelcomeLibraryList": [.body: 3],
                ]
            ),
            (
                "the row replaces the menu with its removal ring and its line, each in nested progress containers, shows the reported step, and restores its menu before the refreshed list arrives",
                [
                    "LibraryRow": [.body: 5],
                    "MacProgressContainer": [.body: 6],
                ]
            ),
        ]
    )
}
