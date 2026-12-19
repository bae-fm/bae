import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicPasswordTurns = TurnException(
        interaction: .changeSettingsSubsonicPassword,
        turns: 4,
        reason:
            "The pane redraws while the password write runs, then the status answer marks the password saved."
    )
    static let changeSettingsSubsonicPasswordExceptions = exceptions(
        of: .changeSettingsSubsonicPassword,
        [
            (
                "The form redraws while saving, and again when the status arrives with the password saved.",
                [
                    "CommittedTextField": [.body: 6],
                    "MacBoxRows": [.body: 4],
                    "MacPopUpButton": [.body: 2],
                    "MacPortField": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 4],
                    "MacSwitch": [.body: 2],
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
