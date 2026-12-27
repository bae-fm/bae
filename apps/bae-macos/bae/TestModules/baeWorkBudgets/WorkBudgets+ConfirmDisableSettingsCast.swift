import BaeKitViews

extension WorkBudgets {
    static let confirmDisableSettingsCastExceptions = exceptions(
        of: .settings(.confirmDisableSettingsCast),
        [
            (
                "The confirmation returns focus to the form before the configuration read removes the receiver sections.",
                [
                    "MacBoxRows": [.body: 8],
                    "SettingsFormSection": [.body: 8],
                ]
            )
        ]
    )
}
