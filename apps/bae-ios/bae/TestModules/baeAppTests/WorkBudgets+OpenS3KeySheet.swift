import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openS3KeySheet`.
extension WorkBudgets {
    static let openS3KeySheetTurns = TurnException(
        interaction: .openS3KeySheet,
        turns: 7,
        reason:
            "the sheet's presentation and the answers the fake hands on while it opens lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openS3KeySheetExceptions: [Exception] = exceptions(
        of: .openS3KeySheet,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosSheet": [.body: 3],
                    "IosSyncStatusContainer": [.body: 4],
                ]
            )
        ]
    )
}
