import BaeKitViews

extension WorkBudgets {
    static let askToDeleteBeforeResetExceptions = exceptions(
        of: .askToDeleteBeforeReset,
        [
            (
                "The Storage form and its rows run again as the confirmation sheet takes the keyboard from Settings.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 2],
                    "MacSwitch": [.body: 2],
                    "SettingToggleRow": [.body: 2],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 2],
                    "StorageSettingsForm": [.body: 2],
                ]
            )
        ]
    )
}
