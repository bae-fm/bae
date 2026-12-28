import BaeKitViews

extension WorkBudgets {
    static let confirmDeleteBeforeResetExceptions = exceptions(
        of: .welcome(.confirmDeleteBeforeReset),
        [
            (
                "The confirmation returns the keyboard to the form before the storage read removes the From before the reset section.",
                [
                    "MacBoxRows": [.body: 11],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 5],
                    "MacSection": [.body: 4],
                    "SettingsFormSection": [.body: 11],
                    "SettingsPane": [.body: 3],
                    "StorageSettingsForm": [.body: 3],
                ]
            ),
            (
                "the From before the reset section shows the deletion's ring as it starts, then leaves as it ends",
                [
                    "BeforeResetSection": [.body: 2]
                ]
            ),
            (
                "the note under the Pinned section reads whether the From before the reset section shows, as the deletion starts and as it ends",
                [
                    "PinnedLocalReleasesNote": [.body: 2]
                ]
            ),
        ]
    )
}
