import BaeKitViews

extension WorkBudgets {
    static let refuseSettingsTokenCopyExceptions = exceptions(
        of: .settings(.refuseSettingsTokenCopy),
        [
            (
                "The form redraws as the token buttons turn off while the token is read, and again as they turn on.",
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
