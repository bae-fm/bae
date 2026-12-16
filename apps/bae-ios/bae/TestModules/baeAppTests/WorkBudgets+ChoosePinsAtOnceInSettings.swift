import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.choosePinsAtOnceInSettings`.
extension WorkBudgets {
    static let choosePinsAtOnceInSettingsTurns = TurnException(
        interaction: .choosePinsAtOnceInSettings,
        turns: 7,
        reason:
            "the push, the answers of the page's reads and the fake's turns lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let choosePinsAtOnceInSettingsExceptions: [Exception] = exceptions(
        of: .choosePinsAtOnceInSettings,
        [
            (
                "the push makes the page's views as it opens, and the environment the push gives them and the answers of the page's reads run them again",
                [
                    "IosList": [.body: 54],
                    "IosNavBar": [.body: 4],
                    "IosRow": [.body: 406],
                    "IosScreen": [.body: 53],
                    "IosSection": [.body: 54],
                    "IosSwipeBack": [.body: 51],
                    "IosSwitch": [.body: 5],
                    "SettingsChoiceScreen": [.body: 51],
                    "SettingsChoiceSection": [.body: 51],
                    "TransfersScreen": [.body: 3],
                ]
            )
        ]
    )
}
