import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicPasswordExceptions = exceptions(
        of: .changeSettingsSubsonicPassword,
        [
            (
                "The form redraws while saving, and again when the status arrives with the password saved. Each redraw runs the port, username and password fields.",
                [
                    "CommittedTextField": [.body: 6],
                    "MacBoxRows": [.body: 4],
                    "MacPopUpButton": [.body: 2],
                    "MacPortField": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 4],
                    "SettingToggleRow": [.body: 2],
                    "SettingsFormSection": [.body: 4],
                    "SettingsPane": [.body: 2],
                    "SubsonicFieldRow": [.body: 8],
                    "SubsonicSettingsContent": [.body: 2],
                ]
            )
        ]
    )
}
