import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicPasswordExceptions = exceptions(
        of: .changeSettingsSubsonicPassword,
        [
            (
                "The field clears after the password write while the server read redraws the form with the saved-password placeholder.",
                [
                    "CommittedTextField": [.body: 3],
                    "MacBoxRows": [.body: 2],
                    "MacPortField": [.body: 1],
                    "MacRow": [.body: 1],
                    "MacSection": [.body: 2],
                    "MacSwitch": [.body: 1],
                    "SettingToggleRow": [.body: 1],
                    "SettingsFormSection": [.body: 2],
                    "SettingsPane": [.body: 1],
                    "SubsonicFieldRow": [.body: 4],
                    "SubsonicSettingsContent": [.body: 1],
                ]
            )
        ]
    )
}
