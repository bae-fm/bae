import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openPlayOn`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openPlayOnExceptions: [Exception] = exceptions(
        of: .openPlayOn,
        [
            (
                "the screen under the sheet runs again as the sheet is presented and the answers the fake hands on while it opens reach it",
                [
                    "IosLibraryScreen": [.body: 2]
                ]
            )
        ]
    )
}
