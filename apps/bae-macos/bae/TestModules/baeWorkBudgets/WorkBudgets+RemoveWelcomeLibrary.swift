import BaeKitViews

extension WorkBudgets {
    static let removeWelcomeLibraryTurns = TurnException(
        interaction: .removeWelcomeLibrary,
        turns: 5,
        reason:
            "the alert closes, the row shows removal progress, and the empty welcome lays out after the list refreshes"
    )

    static let removeWelcomeLibraryExceptions = exceptions(
        of: .removeWelcomeLibrary,
        [
            (
                "the welcome disables its list while the library is being removed, re-enables it when removal ends, then replaces it with the first-run actions after refreshing the listing",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 3],
                    "MacSheetFooter": [.body: 2],
                    "MacWelcomeHome": [.body: 4],
                    "MacWelcomeLibraries": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 4],
                ]
            ),
            (
                "the row replaces the menu with its removal progress and puts the menu back when removal ends, before the refreshed list arrives",
                [
                    "LibraryRow": [.body: 2]
                ]
            ),
        ]
    )
}
