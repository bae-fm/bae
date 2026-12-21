import BaeKitViews

extension WorkBudgets {
    static let confirmDisableSettingsCastExceptions = exceptions(
        of: .confirmDisableSettingsCast,
        [
            (
                "The confirmation returns focus to the form before the configuration read removes the receiver sections.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacSwitch": [.body: 6],
                    "SettingToggleRow": [.body: 3],
                    "SettingsFormSection": [.body: 8],
                ]
            )
        ]
    )
}
