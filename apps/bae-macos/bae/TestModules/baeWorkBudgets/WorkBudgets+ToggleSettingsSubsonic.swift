import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsSubsonicTurns = TurnException(
        interaction: .toggleSettingsSubsonic,
        turns: 4,
        reason:
            "The preferences read updates the switch, then the server read adds its offline status and the required-field notices."
    )
    static let toggleSettingsSubsonicExceptions = exceptions(
        of: .toggleSettingsSubsonic,
        [
            (
                "The pane redraws from separate preferences and server reads as the switch changes and the required-field notices appear.",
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
                    "SubsonicSettingsTab": [.body: 2],
                ]
            )
        ]
    )
}
