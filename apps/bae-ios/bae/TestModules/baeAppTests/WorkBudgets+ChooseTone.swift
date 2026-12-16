import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.chooseTone`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let chooseToneExceptions: [Exception] = exceptions(
        of: .chooseTone,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosList": [.body: 7],
                    "IosNavBar": [.body: 4],
                    "IosRow": [.body: 27],
                    "IosScreen": [.body: 6],
                    "IosSection": [.body: 7],
                    "IosSwipeBack": [.body: 6],
                    "SettingsChoiceScreen": [.body: 4],
                    "SettingsChoiceSection": [.body: 4],
                ]
            )
        ]
    )
}
