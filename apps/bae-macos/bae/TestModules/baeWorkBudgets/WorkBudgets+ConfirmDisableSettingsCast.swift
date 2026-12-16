import BaeKitViews

extension WorkBudgets {
    static let confirmDisableSettingsCastTurns = TurnException(
        interaction: .confirmDisableSettingsCast,
        turns: 4,
        reason:
            "The confirmation closes, then the configuration update removes the receivers and conversion setting."
    )
    static let confirmDisableSettingsCastExceptions = exceptions(
        of: .confirmDisableSettingsCast,
        [
            (
                "The confirmation returns focus to the form before the configuration read removes the receiver sections.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacPopUpButton": [.body: 7],
                    "MacSwitch": [.body: 6],
                    "SettingToggleRow": [.body: 4],
                    "SettingsFormSection": [.body: 8],
                ]
            )
        ]
    )
}
