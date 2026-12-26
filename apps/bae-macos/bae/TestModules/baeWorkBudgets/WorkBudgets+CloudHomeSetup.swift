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
    /// Done before the restore code is made closes the sheet on the Sync
    /// page.
    case finishSetupBeforeTheCode
    /// Cancel during a setup shows the cancel under way.
    case cancelSetup
    /// Set up after a refused setup sends the S3 form again.
    case setUpAgain
    /// Return in a field of the S3 form sets up.
    case pressReturnInField
    /// A click on Set up while a value is missing does nothing.
    case pressSetUpOff
    /// Sign in… after a refused sign-in lists the folders.
    case signInAgain
    /// Look again lists the folders again.
    case lookAgain
    /// Set up on a chosen folder connects it and shows the restore code.
    case setUpFolder
    /// Cancel on the one provider's screen closes the sheet.
    case closeOneProvider
    /// Continue to a provider whose folders can't be listed shows why.
    case continueToFailedList
    /// A click on a folder's row chooses it.
    case chooseFolder
    /// A folder's chevron opens it.
    case openFolder
    /// A folder's chevron, where its folders can't be listed, says why.
    case openUnreadableFolder
    /// Up goes back to the folder above.
    case goUp
    /// Escape in the new folder's name field closes the field.
    case leaveNameField
}

extension WorkBudgets {
    static let cloudHomeSetupTurnExceptions: [TurnException] = [
        // Three repeats of the case give 6 turns each time.
        TurnException(
            interaction: .cloudHomeSetup(.setUpS3),
            turns: 6,
            reason:
                "the form gives way to the setup's running line, the setup's answer shows the restore code's screen, and the code arrives; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.pressReturnInField),
            turns: 6,
            reason:
                "the form gives way to the setup's running line, the setup's answer shows the restore code's screen, and the code arrives; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.setUpAgain),
            turns: 6,
            reason:
                "the refused form gives way to the setup's running line, the setup's answer shows the restore code's screen, and the code arrives; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.setUpFolder),
            turns: 8,
            reason:
                "the folders give way to the setup's running line, its step arrives, the setup's answer shows the restore code's screen, and the code arrives; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.signInAgain),
            turns: 6,
            reason:
                "the refusal gives way to the sign-in's line, then to the folder reading's line, then to the folders; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.continueToFailedList),
            turns: 6,
            reason:
                "the provider's screen shows the sign-in's line, then the folder reading's line, then the failure; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.openFolder),
            turns: 4,
            reason:
                "the folders give way to the folder reading's line and come back; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.goUp),
            turns: 4,
            reason:
                "the folders give way to the folder reading's line and come back; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.openUnreadableFolder),
            turns: 4,
            reason:
                "the folders give way to the folder reading's line and come back; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
        TurnException(
            interaction: .cloudHomeSetup(.lookAgain),
            turns: 4,
            reason:
                "the folders give way to the folder reading's line and come back; after each, the sheet takes its new height and the window lays out again on the next turn"
        ),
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
        ),
        exceptions(
            of: .openSetupFromCloudHomeFirst,
            [
                (
                    "the setup takes the question's place in a sheet that already hangs from the window, so it reads the window's height as it opens and draws again within that height",
                    [
                        "MacSettingsSyncSetup": [.body: 2],
                        "MacSheet": [.body: 2],
                        "MacSheetFooter": [.body: 2],
                        "MacButton": [.body: 4],
                        "MacBoxRows": [.body: 4],
                        "MacSection": [.body: 4],
                        "SettingsFormSection": [.body: 4],
                        "MacRadioRows": [.body: 4],
                        "MacRadioRow": [.body: 16],
                    ]
                )
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.pressReturnInField),
            [
                (
                    "the restore code's section draws again as the code arrives in place of its spinner",
                    [
                        "MacBoxRows": [.body: 5],
                        "MacSection": [.body: 5],
                        "SettingsFormSection": [.body: 5],
                        "MacRestoreCode": [.body: 5],
                    ]
                )
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.setUpAgain),
            [
                (
                    "the restore code's section draws again as the code arrives in place of its spinner",
                    [
                        "MacBoxRows": [.body: 5],
                        "MacSection": [.body: 5],
                        "SettingsFormSection": [.body: 5],
                        "MacRestoreCode": [.body: 5],
                    ]
                ),
                (
                    "the step draws its running line in place of the refused form, and its footer's buttons change with it",
                    [
                        "SetupStep": [.body: 2],
                        "MacSheetFooter": [.body: 3],
                        "MacButton": [.body: 9],
                    ]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.setUpFolder),
            [
                (
                    "the restore code's section draws again as the code arrives in place of its spinner",
                    [
                        "MacBoxRows": [.body: 5],
                        "MacSection": [.body: 5],
                        "SettingsFormSection": [.body: 5],
                        "MacRestoreCode": [.body: 5],
                    ]
                ),
                (
                    "the progress draws the step that arrives after it opens",
                    ["MacProgressContainer": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.signInAgain),
            [
                (
                    "the screen draws the sign-in, the folder reading and then the folders",
                    ["OAuthFolderSetup": [.body: 3]]
                ),
                (
                    "the line over the bar names the sign-in and then the folder reading",
                    [
                        "FolderBrowserWorkLine": [.body: 2],
                        "MacProgress": [.body: 2],
                    ]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.continueToFailedList),
            [
                (
                    "the screen draws as it opens, then the sign-in, the folder reading and the failure",
                    ["OAuthFolderSetup": [.body: 4]]
                ),
                (
                    "the line over the bar names the sign-in and then the folder reading",
                    [
                        "FolderBrowserWorkLine": [.body: 2],
                        "MacProgress": [.body: 2],
                    ]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.openFolder),
            [
                (
                    "the screen draws the folder reading and then the folders inside",
                    ["OAuthFolderSetup": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.goUp),
            [
                (
                    "the screen draws the folder reading and then the folders above",
                    ["OAuthFolderSetup": [.body: 2]]
                ),
                (
                    "Up takes the press and then leaves with the folders",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.openUnreadableFolder),
            [
                (
                    "the screen draws the folder reading and then the folders with the failure",
                    ["OAuthFolderSetup": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .cloudHomeSetup(.lookAgain),
            [
                (
                    "the screen draws the folder reading and then the new folders",
                    ["OAuthFolderSetup": [.body: 2]]
                )
            ]
        ),
    ]
}
