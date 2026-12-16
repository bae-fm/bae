import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openSettingsFromMore`.
extension WorkBudgets {
    static let openSettingsFromMoreTurns = TurnException(
        interaction: .openSettingsFromMore,
        turns: 11,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openSettingsFromMoreExceptions: [Exception] = exceptions(
        of: .openSettingsFromMore,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosLibraryScreen": [.body: 3],
                    "IosNavBar": [.body: 3],
                    "IosRow": [.body: 9],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )
}
