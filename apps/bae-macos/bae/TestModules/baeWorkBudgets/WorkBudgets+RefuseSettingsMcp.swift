import BaeKitViews

extension WorkBudgets {
    static let refuseSettingsMcpExceptions = exceptions(
        of: .refuseSettingsMcp,
        [
            (
                "The form redraws for the pending switch, then the refused write restores it and adds the save error.",
                [
                    "AutomationSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 4],
                    "MacButton": [.body: 9],
                    "MacFieldRow": [.body: 2],
                    "MacRow": [.body: 4],
                    "MacSection": [.body: 4],
                    "MacSwitch": [.body: 2],
                    "McpStatusRow": [.body: 2],
                    "SettingsFormSection": [.body: 4],
                    "SettingsPane": [.body: 2],
                ]
            )
        ]
    )
}
