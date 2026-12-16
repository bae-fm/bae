import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openAbout`.
extension WorkBudgets {
    static let openAboutTurns = TurnException(
        interaction: .openAbout,
        turns: 7,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openAboutExceptions: [Exception] = exceptions(
        of: .openAbout,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosNavBar": [.body: 4],
                    "IosRow": [.body: 10],
                    "IosSwipeBack": [.body: 4],
                ]
            )
        ]
    )
}
