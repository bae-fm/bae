import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.turnOffPlayOnOtherDevicesWhilePlaying`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let turnOffPlayOnOtherDevicesWhilePlayingExceptions: [Exception] = exceptions(
        of: .turnOffPlayOnOtherDevicesWhilePlaying,
        [
            (
                "the page runs again as the question opens, as it closes, and as the read turns the switch off",
                [
                    "IosList": [.body: 9],
                    "IosRow": [.body: 17],
                    "IosScreen": [.body: 3],
                    "IosSection": [.body: 9],
                    "IosSettingsPlayback": [.body: 3],
                    "SettingsChoiceSection": [.body: 3],
                ]
            )
        ]
    )
}
