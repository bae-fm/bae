import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openRenameLibrary`.
extension WorkBudgets {
    static let openRenameLibraryTurns = TurnException(
        interaction: .openRenameLibrary,
        turns: 6,
        reason:
            "the sheet's presentation and the answers the fake hands on while it opens lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openRenameLibraryExceptions: [Exception] = exceptions(
        of: .openRenameLibrary,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosList": [.body: 4],
                    "IosSection": [.body: 4],
                    "IosSheet": [.body: 3],
                    "IosTextField": [.body: 3],
                ]
            )
        ]
    )
}
