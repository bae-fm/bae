import BaeKitViews

extension WorkBudgets {
    static let confirmDisableSettingsDiscogsTurns = TurnException(
        interaction: .confirmDisableSettingsDiscogs,
        turns: 4,
        reason:
            "The confirmation returns focus to the form, then the configuration and key check update the key field."
    )
    static let confirmDisableSettingsDiscogsExceptions = exceptions(
        of: .confirmDisableSettingsDiscogs,
        [
            (
                "The confirmation returns focus to the form, then the settings read and the key check redraw the switched-off key section.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 3],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 3],
                    "MacSwitch": [.body: 12],
                    "SettingToggleRow": [.body: 12],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
