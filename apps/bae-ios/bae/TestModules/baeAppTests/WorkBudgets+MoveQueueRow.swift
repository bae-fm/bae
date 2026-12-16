import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.moveQueueRow`.
extension WorkBudgets {
    static let moveQueueRowTurns = TurnException(
        interaction: .moveQueueRow,
        turns: 5,
        reason:
            "the lift and the move lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let moveQueueRowExceptions: [Exception] = exceptions(
        of: .moveQueueRow,
        [
            (
                "the lifted row and the move run the lane's rows and its sheet again",
                [
                    "IosButton": [.body: 5],
                    "IosQueueSection": [.body: 5],
                    "IosQueueSheet": [.body: 3],
                    "IosSheet": [.body: 3],
                    "IosTrackMenuItems": [.body: 9],
                    "IosTrackRow": [.body: 9],
                    "TrackRow": [.body: 9],
                ]
            )
        ]
    )
}
