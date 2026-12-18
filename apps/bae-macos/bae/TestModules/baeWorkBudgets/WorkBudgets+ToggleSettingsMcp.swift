import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsMcpTurns = TurnException(
        interaction: .toggleSettingsMcp,
        turns: 8,
        reason:
            "The pane lays out for the pending switch, the stored setting and the removal of the server address."
    )
    static let toggleSettingsMcpExceptions = exceptions(
        of: .toggleSettingsMcp,
        [
            (
                "The form redraws for the pending switch, stored preferences, server status and the end of the save.",
                [
                    "AutomationSettingsContent": [.body: 4],
                    "MacBoxRows": [.body: 8],
                    // Repeats count from 12 to 16.
                    "MacButton": [.body: 16],
                    "MacFieldRow": [.body: 4],
                    // Repeats count 7 or 8.
                    "MacRow": [.body: 8],
                    // Repeats count 7 or 8.
                    "MacSection": [.body: 8],
                    "MacSwitch": [.body: 4],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 4],
                ]
            )
        ]
    )
}
