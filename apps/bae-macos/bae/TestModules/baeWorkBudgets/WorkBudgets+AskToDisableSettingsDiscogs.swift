import BaeKitViews

extension WorkBudgets {
    static let askToDisableSettingsDiscogsExceptions = exceptions(
        of: .askToDisableSettingsDiscogs,
        [
            (
                "The import switches update their appearance as the confirmation takes the keyboard from Settings.",
                [
                    "MacSwitch": [.body: 8],
                    "SettingToggleRow": [.body: 8],
                ]
            )
        ]
    )
}
