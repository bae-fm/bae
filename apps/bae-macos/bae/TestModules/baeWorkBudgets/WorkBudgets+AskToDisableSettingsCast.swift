import BaeKitViews

extension WorkBudgets {
    static let askToDisableSettingsCastExceptions = exceptions(
        of: .askToDisableSettingsCast,
        [
            (
                "The playback controls update their appearance as the confirmation sheet takes the keyboard from Settings.",
                [
                    "MacPopUpButton": [.body: 4],
                    "MacSwitch": [.body: 4],
                    "SettingToggleRow": [.body: 2],
                ]
            )
        ]
    )
}
