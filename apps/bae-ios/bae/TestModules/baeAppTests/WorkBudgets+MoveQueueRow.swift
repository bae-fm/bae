import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.moveQueueRow`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let moveQueueRowExceptions: [Exception] = exceptions(
        of: .moveQueueRow,
        [
            (
                "the new playing track and the new count of what's playing from run its sheet again",
                [
                    "IosQueueSheet": [.body: 2],
                    "IosSheet": [.body: 2],
                ]
            ),
            (
                "the pending drop and then the new count of what's playing from run its rows",
                [
                    "QueueLaneRows": [.body: 2]
                ]
            ),
        ]
    )
}
