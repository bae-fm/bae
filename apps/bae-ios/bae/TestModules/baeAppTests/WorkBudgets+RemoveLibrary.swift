import BaeKitViews

/// The window lays out in more turns than the default as the removal of another library runs.
extension WorkBudgets {
    static let removeLibraryTurns = TurnException(
        interaction: .removeLibrary,
        turns: 6,
        reason:
            "the question's closing, the removal's steps on the row and the new listing lay the window out in turns of their own, and the fake hands the answers on"
    )

    /// Each view type over its default as the removal of another library runs, by why.
    static let removeLibraryExceptions: [Exception] = exceptions(
        of: .removeLibrary,
        [
            (
                "the row runs as the removal's steps replace its menu with a spinner, and again when the listing answers without it; its progress container and its menu run with it, and the alerts view runs as the question goes",
                [
                    "IosMoreMenu": [.body: 5],
                    "IosProgressContainer": [.body: 4],
                    "IosRow": [.body: 5],
                    "IosSpinner": [.body: 2],
                    "LibraryRemovalAlerts": [.body: 3],
                    "LibraryRow": [.body: 7],
                ]
            )
        ]
    )
}
