import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.chooseTrackRatings`.
extension WorkBudgets {
    static let chooseTrackRatingsTurns = TurnException(
        interaction: .chooseTrackRatings,
        turns: 7,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let chooseTrackRatingsExceptions: [Exception] = exceptions(
        of: .chooseTrackRatings,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "AdminChangesList": [.body: 4],
                    "IosList": [.body: 8],
                    "IosNavBar": [.body: 4],
                    "IosRow": [.body: 19],
                    "IosScreen": [.body: 7],
                    "IosSection": [.body: 8],
                    "IosSwipeBack": [.body: 7],
                    "LibrarySettingsScreen": [.body: 4],
                    "SettingsChoiceScreen": [.body: 4],
                    "SettingsChoiceSection": [.body: 4],
                ]
            )
        ]
    )
}
