import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.moveQueueRow`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let moveQueueRowExceptions: [Exception] = exceptions(
        of: .moveQueueRow,
        [
            (
                "the lifted row and the move run its sheet again",
                [
                    "IosQueueSheet": [.body: 3],
                    "IosSheet": [.body: 3],
                ]
            )
        ]
    )
}
