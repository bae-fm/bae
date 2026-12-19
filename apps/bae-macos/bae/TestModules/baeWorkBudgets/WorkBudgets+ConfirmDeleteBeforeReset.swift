import BaeKitViews

extension WorkBudgets {
    static let confirmDeleteBeforeResetExceptions = exceptions(
        of: .confirmDeleteBeforeReset,
        [
            (
                "The confirmation returns the keyboard to the form before the storage read removes the From before the reset section.",
                [
                    "MacBoxRows": [.body: 11],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 5],
                    "MacSection": [.body: 4],
                    "MacSwitch": [.body: 3],
                    "SettingToggleRow": [.body: 3],
                    "SettingsFormSection": [.body: 11],
                    "SettingsPane": [.body: 3],
                    "StorageSettingsForm": [.body: 3],
                ]
            )
        ]
    )
}
