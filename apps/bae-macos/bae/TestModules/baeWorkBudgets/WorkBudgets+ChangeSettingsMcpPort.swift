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
                "The form redraws while saving, when the stored port and the server status arrive, and when the controls become available again.",
                [
                    "AutomationSettingsContent": [.body: 4],
                    "MacBoxRows": [.body: 8],
                    "MacButton": [.body: 14],
                    "MacFieldRow": [.body: 4],
                    "MacRow": [.body: 8],
                    "MacSection": [.body: 7],
                    "MacSwitch": [.body: 4],
                    "SecondaryButtonStyle.Face": [.body: 8],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 4],
                ]
            )
        ]
    )
}
