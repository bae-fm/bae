import BaeKitViews

extension WorkBudgets {
    static let cancelDeleteBeforeResetExceptions = exceptions(
        of: .welcome(.cancelDeleteBeforeReset),
        [
            (
                "The Storage form and its rows run again as the confirmation returns the keyboard to Settings.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSection": [.body: 2],
                    "SettingsFormSection": [.body: 8],
                    "SettingsPane": [.body: 2],
                    "StorageSettingsForm": [.body: 2],
                ]
            )
        ]
    )
}
