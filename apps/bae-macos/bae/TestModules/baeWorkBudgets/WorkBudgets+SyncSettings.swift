import BaeKitViews

extension WorkBudgets {
    static let openSyncSettingsExceptions = exceptions(
        of: .openSyncSettings,
        [
            (
                "The navigation stack builds the Sync destination and updates its heading and form sections as the page opens.",
                [
                    "MacBackButton": [.body: 2],
                    "MacPageHeading": [.body: 2],
                    "MacSection": [.body: 4],
                    "MacSyncStatus": [.body: 2],
                    "SyncSettingsPage": [.body: 2],
                ]
            )
        ]
    )
}
