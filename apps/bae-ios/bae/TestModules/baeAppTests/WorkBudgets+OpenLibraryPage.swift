import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openLibraryPage`.
extension WorkBudgets {
    static let openLibraryPageTurns = TurnException(
        interaction: .openLibraryPage,
        turns: 9,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let openLibraryPageExceptions: [Exception] = exceptions(
        of: .openLibraryPage,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosList": [.body: 6],
                    "IosNavBar": [.body: 4],
                    "IosRow": [.body: 19],
                    "IosScreen": [.body: 5],
                    "IosSection": [.body: 6],
                    "IosSwipeBack": [.body: 4],
                    "LibrarySettingsScreen": [.body: 4],
                ]
            )
        ]
    )
}
