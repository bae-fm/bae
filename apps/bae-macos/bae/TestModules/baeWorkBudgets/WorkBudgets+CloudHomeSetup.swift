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
    /// Escape on the restore code leaves it on screen.
    case escapeRestoreCode
}

extension WorkBudgets {
    static let cloudHomeSetupTurnExceptions: [TurnException] = [
        // Three repeats of the case give 6 turns each time.
        TurnException(
            interaction: .cloudHomeSetup(.setUpS3),
            turns: 6,
            reason:
                "the form gives way to the setup's running line, the setup's answer shows the restore code's screen, and the code arrives; after each, the sheet takes its new height and the window lays out again on the next turn"
        )
    ]

    static let cloudHomeSetupExceptions: [[Exception]] = [
        exceptions(
            of: .cloudHomeSetup(.setUpS3),
            [
                (
                    // Three repeats of the case give these counts each time.
                    "the restore code's section draws again as the code arrives in place of its spinner",
                    [
                        "MacBoxRows": [.body: 5],
                        "MacSection": [.body: 5],
                        "SettingsFormSection": [.body: 5],
                        "MacRestoreCode": [.body: 5],
                    ]
                )
            ]
        )
    ]
}
