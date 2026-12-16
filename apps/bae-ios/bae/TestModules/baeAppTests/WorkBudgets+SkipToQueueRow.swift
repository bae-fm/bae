import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.skipToQueueRow`.
extension WorkBudgets {
    static let skipToQueueRowTurns = TurnException(
        interaction: .skipToQueueRow,
        turns: 7,
        reason:
            "the sheet's dismissal and the answers the fake hands on lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let skipToQueueRowExceptions: [Exception] = exceptions(
        of: .skipToQueueRow,
        [
            (
                "the sheet closes as the core skips, and the screen under it lays out its artwork again",
                [
                    "Artwork": [.body: 6],
                    "IosFullPlayer": [.body: 2],
                    "IosFullPlayerScreen": [.body: 2],
                    "IosLibraryScreen": [.body: 3],
                    "IosTrackMenuItems": [.body: 7],
                    "IosTrackMore": [.body: 2],
                    "PlayerSeekLine": [.body: 2],
                ]
            )
        ]
    )
}
