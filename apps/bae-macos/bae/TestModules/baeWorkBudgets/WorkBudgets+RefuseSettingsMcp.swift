import BaeKitViews

extension WorkBudgets {
    static let refuseSettingsMcpTurns = TurnException(
        interaction: .refuseSettingsMcp,
        turns: 4,
        reason:
            "The pane lays out the pending switch, then restores the stored setting and presents the save error."
    )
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
                    "SecondaryButtonStyle.Face": [.body: 8],
                    "SettingsFormSection": [.body: 4],
                    "SettingsPane": [.body: 2],
                ]
            )
        ]
    )
}
