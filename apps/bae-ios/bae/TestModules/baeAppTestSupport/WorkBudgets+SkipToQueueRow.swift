import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.skipToQueueRow`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let skipToQueueRowExceptions: [Exception] = exceptions(
        of: .skipToQueueRow,
        [
            (
                "the sheet closes as the core skips, and the player runs again",
                [
                    "IosFullPlayer": [.body: 2],
                    "IosPlaybackFullPlayer": [.body: 2],
                    "IosTrackMore": [.body: 2],
                    "IosSeekBarContainer": [.body: 2],
                ]
            )
        ]
    )
}
