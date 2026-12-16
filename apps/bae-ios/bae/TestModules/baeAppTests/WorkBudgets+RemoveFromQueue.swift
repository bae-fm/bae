import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.removeFromQueue`.
extension WorkBudgets {
    static let removeFromQueueTurns = TurnException(
        interaction: .removeFromQueue,
        turns: 3,
        reason:
            "the removal and the queue that answers it lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let removeFromQueueExceptions: [Exception] = exceptions(
        of: .removeFromQueue,
        [
            (
                "the row's menu and the removal run the rows of the lane again",
                [
                    "IosTrackMenuLayer": [.body: 3],
                    "IosTrackRow": [.body: 13],
                ]
            )
        ]
    )
}
