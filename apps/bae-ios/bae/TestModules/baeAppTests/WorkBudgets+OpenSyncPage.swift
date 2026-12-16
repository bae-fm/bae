import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openSyncPage`.
extension WorkBudgets {
    static let openSyncPageTurns = TurnException(
        interaction: .openSyncPage,
        turns: 8,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openSyncPageExceptions: [Exception] = exceptions(
        of: .openSyncPage,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosNavBar": [.body: 4],
                    "IosRestoreCodeContainer": [.body: 4],
                    "IosSwipeBack": [.body: 4],
                    "IosSyncStatusContainer": [.body: 6],
                ]
            )
        ]
    )
}
