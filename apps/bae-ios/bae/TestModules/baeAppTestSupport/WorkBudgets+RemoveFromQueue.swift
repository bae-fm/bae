import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.removeFromQueue`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let removeFromQueueExceptions: [Exception] = exceptions(
        of: .removeFromQueue,
        [
            (
                "the row's menu and the removal run the rows of the lane again",
                [
                    "IosTrackRow": [.body: 6]
                ]
            ),
            (
                "the new count and the new rows of what's playing from arrive one after the other",
                [
                    "QueueLaneRows": [.body: 2]
                ]
            ),
        ]
    )
}
