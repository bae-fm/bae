import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.choosePinsAtOnceInSettings`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let choosePinsAtOnceInSettingsExceptions: [Exception] = exceptions(
        of: .choosePinsAtOnceInSettings,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosList": [.body: 4],
                    "IosNavBar": [.body: 3],
                    "IosRow": [.body: 20],
                    "IosScreen": [.body: 3],
                    "IosSection": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                    "IosSwitch": [.body: 3],
                    "SettingsChoiceScreen": [.body: 2],
                    "SettingsChoiceSection": [.body: 2],
                ]
            )
        ]
    )
}
