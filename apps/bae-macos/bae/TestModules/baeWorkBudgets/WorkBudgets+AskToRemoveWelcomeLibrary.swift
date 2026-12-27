import BaeKitViews

extension WorkBudgets {
    static let askToRemoveWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.askToRemoveWelcomeLibrary),
        turns: 3,
        reason:
            "the row shows the count in progress, shows its menu again when the count returns, and the window presents the confirmation"
    )

    static let askToRemoveWelcomeLibraryExceptions = exceptions(
        of: .welcome(.askToRemoveWelcomeLibrary),
        [
            (
                "the row swaps its menu for the spinner while the app counts unsent changes and swaps it back when the count returns",
                [
                    "LibraryRow": [.body: 2]
                ]
            )
        ]
    )
}
