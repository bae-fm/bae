import BaeKitViews

extension WorkBudgets {
    static let openSyncSettingsExceptions = exceptions(
        of: .openSyncSettings,
        [
            (
                "The navigation stack builds the Sync destination and updates its heading and form sections as the page opens.",
                [
                    "MacBackButton": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacPageHeading": [.body: 2],
                    "MacSection": [.body: 4],
                    "MacSyncStatus": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                    "SyncSettingsPage": [.body: 2],
                    "UndoneSetupLine": [.body: 2],
                ]
            )
        ]
    )

    static let showRestoreCodeExceptions = exceptions(
        of: .showRestoreCode,
        [
            (
                "The button shows its pressed state and changes its label from Show to Hide.",
                [
                    "SecondaryButtonStyle.Face": [.body: 4]
                ]
            )
        ]
    )
}
