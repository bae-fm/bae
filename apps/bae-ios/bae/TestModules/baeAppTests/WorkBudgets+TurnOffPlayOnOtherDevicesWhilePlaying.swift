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
                    "IosList": [.body: 11],
                    "IosRow": [.body: 22],
                    "IosScreen": [.body: 3],
                    "IosSection": [.body: 11],
                    "IosSwitch": [.body: 6],
                    "PlaybackSettingsScreen": [.body: 3],
                    "SettingsChoiceSection": [.body: 3],
                ]
            )
        ]
    )
}
