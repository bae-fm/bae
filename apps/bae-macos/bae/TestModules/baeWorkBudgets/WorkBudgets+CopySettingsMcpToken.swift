import BaeKitViews

extension WorkBudgets {
    static let copySettingsMcpTokenExceptions = exceptions(
        of: .settings(.copySettingsMcpToken),
        [
            (
                "The Save and token buttons turn off while the token is read, and turn back on as its line appears under the status.",
                [
                    "AutomationSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 4],
                    "MacButton": [.body: 6],
                    "MacFieldRow": [.body: 2],
                    "MacSection": [.body: 4],
                    "SettingsFormSection": [.body: 4],
                    "SettingsPane": [.body: 2],
                ]
            )
        ]
    )
}
