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
                    "IosList": [.body: 6],
                    "IosNavBar": [.body: 3],
                    "IosRow": [.body: 26],
                    "IosScreen": [.body: 5],
                    "IosSection": [.body: 6],
                    "IosSwipeBack": [.body: 3],
                    "SettingsChoiceScreen": [.body: 3],
                    "SettingsChoiceSection": [.body: 3],
                ]
            )
        ]
    )
}
