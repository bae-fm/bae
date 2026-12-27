import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicPasswordExceptions = exceptions(
        of: .settings(.changeSettingsSubsonicPassword),
        [
            (
                "The form redraws while saving, and again when the status arrives with the password saved. Saving makes the password field again, which empties it, and the status then gives it the saved password's dots.",
                [
                    "CommittedTextField": [.body: 2],
                    "SubsonicField": [.body: 2],
                    "MacBoxRows": [.body: 4],
                    "MacPopUpButton": [.body: 2],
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
