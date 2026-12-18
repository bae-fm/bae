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
                    "MacButton": [.body: 12],
                    "MacFieldRow": [.body: 4],
                    "MacRow": [.body: 7],
                    "MacSection": [.body: 7],
                    "MacSwitch": [.body: 4],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 4],
                ]
            )
        ]
    )
}
