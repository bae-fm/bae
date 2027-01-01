import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsSubsonicExceptions = exceptions(
        of: .settings(.toggleSettingsSubsonic),
        [
            (
                "The pane redraws from separate preferences and server reads as the switch changes and the required-field notices appear.",
                [
                    "MacBoxRows": [.body: 4],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 4],
                    "SettingToggleRow": [.body: 2],
                    "SettingsFormSection": [.body: 4],
                    "SettingsPane": [.body: 2],
                    "SettingsFieldRow": [.body: 8],
                    "SubsonicSettingsContent": [.body: 2],
                    "MacSettingsSubsonic": [.body: 2],
                ]
            )
        ]
    )
}
