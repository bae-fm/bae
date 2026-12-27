import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsMcpExceptions = exceptions(
        of: .settings(.toggleSettingsMcp),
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

    static let toggleSettingsMcpWhileSavingExceptions = exceptions(
        of: .settings(.toggleSettingsMcpWhileSaving),
        [
            (
                "The switch turns on and off again, the status shows the server start and stop, and the form redraws for each pending switch and each save's write.",
                [
                    "AutomationSettingsContent": [.body: 5],
                    "MacBoxRows": [.body: 14],
                    "MacButton": [.body: 15],
                    "MacFieldRow": [.body: 5],
                    "MacRow": [.body: 4],
                    "MacSection": [.body: 10],
                    "MacSettingsAutomation": [.body: 2],
                    "MacSwitch": [.body: 2],
                    "McpStatusNotice": [.body: 2],
                    "McpStatusRow": [.body: 2],
                    "SettingsFormSection": [.body: 14],
                    "SettingsPane": [.body: 5],
                ]
            )
        ]
    )
}
