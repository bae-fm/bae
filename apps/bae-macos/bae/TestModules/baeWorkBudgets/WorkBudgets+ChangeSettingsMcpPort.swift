import BaeKitViews

extension WorkBudgets {
    static let changeSettingsMcpPortTurns = TurnException(
        interaction: .changeSettingsMcpPort,
        turns: 4,
        reason:
            "The pane redraws while the settings write runs, then the stored port and the status answer update the form."
    )
    static let changeSettingsMcpPortExceptions = exceptions(
        of: .changeSettingsMcpPort,
        [
            (
                "The form redraws while saving, when the stored port arrives and when the controls become available again, and the Status row also as the status read starts and answers.",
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
                    // Repeats count 3 or 4.
                    "McpStatusRow": [.body: 4],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 3],
                ]
            )
        ]
    )
}
