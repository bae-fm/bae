import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openS3KeySheet`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openS3KeySheetExceptions: [Exception] = exceptions(
        of: .openS3KeySheet,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosSyncStatusContainer": [.body: 2],
                ]
            )
        ]
    )
}
