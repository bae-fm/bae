import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.chooseKeepUpTo`.
extension WorkBudgets {
    static let chooseKeepUpToTurns = TurnException(
        interaction: .chooseKeepUpTo,
        turns: 6,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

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
