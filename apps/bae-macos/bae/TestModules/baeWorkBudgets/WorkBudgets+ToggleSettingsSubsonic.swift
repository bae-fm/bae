import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsSubsonicExceptions = exceptions(
        of: .toggleSettingsSubsonic,
        [
            (
                "The pane redraws from separate preferences and server reads as the switch changes and the required-field notices appear. Each redraw runs the port, username and password fields, and the second gives the username's and the password's their red edges.",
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
                    "MacSettingsSubsonic": [.body: 2],
                ]
            )
        ]
    )
}
