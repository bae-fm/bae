import WorkBudgetTable

/// What the person does in the cloud home setup sheet.
enum CloudHomeSetupInteraction: Hashable, Sendable {
    /// A click on a provider's row selects it.
    case chooseProvider
    /// Continue opens the chosen provider's screen.
    case continueToProvider
    /// Cancel on a provider's screen goes back to the list.
    case leaveProviderScreen
    /// Cancel on the list closes the sheet.
    case closeProviderList
    /// Set up on the S3 form connects the bucket and shows the restore code.
    case setUpS3
    /// Done on the restore code closes the sheet.
    case finishSetup
}

extension WorkBudgets {
    static let cloudHomeSetupTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .cloudHomeSetup(.setUpS3),
            turns: 6,
            reason:
                "the form gives way to the setup's running line, the setup's answer shows the restore code step, and the restore code's read answers"
        )
    ]

    static let cloudHomeSetupExceptions: [[Exception]] = [
        exceptions(
            of: .cloudHomeSetup(.setUpS3),
            [
                (
                    "the setup step draws again as the setup starts and shows its running line",
                    [
                        "SetupStep": [.body: 2],
                        "StorageSetupRunLine": [.body: 2],
                    ]
                ),
                (
                    "the restore code step takes the form's place and its sections draw again as the restore code's read answers",
                    [
                        "MacBoxRows": [.body: 11],
                        "MacSection": [.body: 11],
                        "SettingsFormSection": [.body: 11],
                        "MacRestoreCode": [.body: 7],
                        "MacButton": [.body: 10],
                        "MacSheetFooter": [.body: 3],
                    ]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.finishSetup),
            [
                (
                    "Done opens the Sync page, whose views draw as the page appears and again as its sync status and restore code reads answer",
                    [
                        "SyncSettingsPage": [.body: 4],
                        "MacSyncStatus": [.body: 4],
                        "MacPageHeading": [.body: 4],
                        "MacBackButton": [.body: 4],
                        "MacSection": [.body: 4],
                    ]
                )
            ]
        ),
    ]
}
