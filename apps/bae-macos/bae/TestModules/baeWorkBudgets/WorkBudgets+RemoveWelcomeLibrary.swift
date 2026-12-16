import BaeKitViews

extension WorkBudgets {
    static let removeWelcomeLibraryTurns = TurnException(
        interaction: .removeWelcomeLibrary,
        turns: 7,
        reason:
            "the alert closes, the row switches to the removal step, and the chooser refreshes its list after re-enabling the other row"
    )

    static let removeWelcomeLibraryExceptions = exceptions(
        of: .removeWelcomeLibrary,
        [
            (
                "the chooser disables and re-enables the other row and Add library, then removes the finished row when the listing refreshes",
                [
                    "MacButton": [.body: 9],
                    "MacIconButton": [.body: 5],
                    "MacMenuOpener": [.body: 9],
                    "MacMoreMenu": [.body: 5],
                    "MacSheetFooter": [.body: 4],
                    "MacWelcomeHome": [.body: 4],
                    "MacWelcomeLibraries": [.body: 4],
                ]
            ),
            (
                "the row replaces the menu with its removal progress, shows the reported step, and restores its menu before the refreshed list arrives",
                [
                    "LibraryRow": [.body: 6],
                    "MacProgressContainer": [.body: 3],
                ]
            ),
        ]
    )
}
