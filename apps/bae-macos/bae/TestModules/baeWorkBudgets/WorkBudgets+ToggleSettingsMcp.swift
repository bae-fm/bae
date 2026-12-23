import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsMcpExceptions = exceptions(
        of: .toggleSettingsMcp,
        [
            (
                "The form redraws for the pending switch, the stored preferences and the end of the save.",
                [
                    "AutomationSettingsContent": [.body: 3],
                    "MacBoxRows": [.body: 8],
                    // Repeats count 9 or 12.
                    "MacButton": [.body: 12],
                    "MacFieldRow": [.body: 3],
                    // Repeats count 6 or 7.
                    "MacRow": [.body: 7],
                    "MacSection": [.body: 6],
                    "MacSwitch": [.body: 3],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 3],
                ]
            )
        ]
    )
}
