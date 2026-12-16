import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.chooseKeepUpTo`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let chooseKeepUpToExceptions: [Exception] = exceptions(
        of: .chooseKeepUpTo,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosNavBar": [.body: 4],
                    "IosSwipeBack": [.body: 4],
                    "IosSwitch": [.body: 3],
                ]
            )
        ]
    )
}
