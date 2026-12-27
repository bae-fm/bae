import BaeKitViews

extension WorkBudgets {
    static let askToDeleteWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.askToDeleteWelcomeLibrary),
        turns: 3,
        reason:
            "the row shows the count in progress, then restores its menu and presents the Delete confirmation"
    )

    static let askToDeleteWelcomeLibraryExceptions = exceptions(
        of: .welcome(.askToDeleteWelcomeLibrary),
        [
            (
                "the row replaces its menu with a spinner while the count runs and shows the menu when the count returns",
                ["LibraryRow": [.body: 2]]
            )
        ]
    )
}
