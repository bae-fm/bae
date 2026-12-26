import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openSyncPage`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openSyncPageExceptions: [Exception] = exceptions(
        of: .openSyncPage,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosNavBar": [.body: 3],
                    "IosRestoreCodeContainer": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                    "IosSyncStatusContainer": [.body: 4],
                ]
            )
        ]
    )
}
