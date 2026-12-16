import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicPasswordTurns = TurnException(
        interaction: .changeSettingsSubsonicPassword,
        turns: 4,
        reason:
            "The password field clears after the write, then the server read supplies the saved-password placeholder."
    )
    static let changeSettingsSubsonicPasswordExceptions = exceptions(
        of: .changeSettingsSubsonicPassword,
        [
            (
                "The field clears after the password write while the server read redraws the form with the saved-password placeholder.",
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
