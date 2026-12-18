import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.skipToQueueRow`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let skipToQueueRowExceptions: [Exception] = exceptions(
        of: .skipToQueueRow,
        [
            (
                "the sheet closes as the core skips, and the player and the screen under it run again",
                [
                    "IosFullPlayer": [.body: 2],
                    "IosFullPlayerScreen": [.body: 2],
                    "IosLibraryScreen": [.body: 2],
                    "IosTrackMore": [.body: 2],
                    "PlayerSeekLine": [.body: 2],
                ]
            )
        ]
    )
}
