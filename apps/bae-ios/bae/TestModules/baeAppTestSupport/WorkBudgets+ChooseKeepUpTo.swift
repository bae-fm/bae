import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.storage(.chooseKeepUpTo)`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let chooseKeepUpToExceptions: [Exception] = exceptions(
        of: .storage(.chooseKeepUpTo),
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosNavBar": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )
}
