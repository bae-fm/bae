import BaeKitViews

/// The window lays out in more turns than the default as the question about removing another library shows.
extension WorkBudgets {
    static let askToRemoveLibraryTurns = TurnException(
        interaction: .askToRemoveLibrary,
        turns: 6,
        reason:
            "the menu's closing, the count of what removing loses and the question's presentation lay the window out in turns of their own, and the fake hands the answers on"
    )

    /// Each view type over its default as the question about removing another library shows, by why.
    static let askToRemoveLibraryExceptions: [Exception] = exceptions(
        of: .askToRemoveLibrary,
        [
            (
                "the row shows the steps of the open that counts what removing loses in place of its menu, and its menu again when the question shows; the alerts view runs as the question shows",
                [
                    "IosMoreMenu": [.body: 3],
                    "IosRow": [.body: 3],
                    "LibraryRemovalAlerts": [.body: 2],
                    "LibraryRow": [.body: 4],
                ]
            )
        ]
    )
}
