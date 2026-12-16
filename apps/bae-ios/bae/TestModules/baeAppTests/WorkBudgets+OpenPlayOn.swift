import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openPlayOn`.
extension WorkBudgets {
    static let openPlayOnTurns = TurnException(
        interaction: .openPlayOn,
        turns: 4,
        reason:
            "the sheet's presentation and the answers the fake hands on while it opens lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openPlayOnExceptions: [Exception] = exceptions(
        of: .openPlayOn,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosCastRow": [.body: 6],
                    "IosLibraryScreen": [.body: 3],
                    "IosList": [.body: 6],
                    "IosPlaybackCastPicker": [.body: 3],
                    "IosSection": [.body: 5],
                    "IosSheet": [.body: 5],
                ]
            )
        ]
    )
}
