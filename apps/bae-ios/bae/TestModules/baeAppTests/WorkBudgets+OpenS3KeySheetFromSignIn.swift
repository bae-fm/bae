import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openS3KeySheetFromSignIn`.
extension WorkBudgets {
    static let openS3KeySheetFromSignInTurns = TurnException(
        interaction: .openS3KeySheetFromSignIn,
        turns: 6,
        reason:
            "the sheet's presentation and the answers the fake hands on while it opens lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openS3KeySheetFromSignInExceptions: [Exception] = exceptions(
        of: .openS3KeySheetFromSignIn,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosList": [.body: 4],
                    "IosRow": [.body: 3],
                    "IosSection": [.body: 4],
                    "IosSheet": [.body: 3],
                    "IosSyncStatus": [.body: 3],
                    "IosSyncStatusContainer": [.body: 3],
                ]
            )
        ]
    )
}
