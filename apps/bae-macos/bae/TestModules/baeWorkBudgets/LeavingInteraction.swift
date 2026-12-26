import BaeKitViews

/// What the person starts and then leaves, or follows with another action,
/// while core still works on it.
enum LeavingInteraction: Hashable, Sendable {
    /// Pin, then the album's page closes, then the pin fails.
    case closeAlbumPageWhilePinning
    /// Move to cloud, then Done closes the Storage sheet, then the move
    /// fails.
    case closeStorageSheetWhileMoving
    /// A track's Save as…, then the album's page closes, then the save fails.
    case closeAlbumPageWhileSavingTrack
    /// Add heart on the album, then its page closes, then the save fails.
    case closeAlbumPageWhileSavingHeart
    /// Edit…, then the album's page closes, then core answers with the
    /// release to edit.
    case closeAlbumPageWhileOpeningEditor
    /// Save on the Discogs key, then another Settings pane, then Discogs
    /// turns the key down.
    case leaveImportPaneWhileSavingKey
    /// The MCP switch, then another Settings pane, then the save fails.
    case leaveAutomationPaneWhileSaving
    /// The MCP switch while Rotate token's write runs.
    case switchMcpWhileRotatingToken
    /// A format's new name, then Done, then core refuses the name.
    case closeSaveFormatWhileRenaming
    /// A format's new name, then Done in the turn of the main thread that
    /// takes core's refusal of the name.
    case closeSaveFormatAsTheNameIsRefused
    /// A format's new name, then another window changes the Settings page,
    /// then core refuses the name.
    case openSettingsPageWhileRenaming
    /// Cancel invite, then Done, then core refuses the cancel.
    case closeInviteCodeWhileCancelling
    /// Create invite, then the Activity panel's Subsonic button, then core
    /// refuses the invite.
    case leavePeoplePaneWhileInviting
    /// Save on the rename sheet, then the Activity panel's Subsonic button,
    /// then core refuses the name.
    case leavePeoplePaneWhileRenaming
    /// Core refuses a role change once the person went back to the Library
    /// page.
    case failARoleChangeAfterLeavingThePeoplePane
    /// Core refuses a role change while the library it was for closes.
    case failARoleChangeAsTheLibraryCloses
    /// Core answers a picture change, and the one made after it, which waited
    /// for that answer.
    case answerPictureChangesInTurn
    /// Core says a removal has not arrived once the person who confirmed the
    /// cut-off went back to the Library page.
    case refuseACutOffAfterLeavingThePeoplePane
    /// A device's removal ends once the person who asked for it went back to
    /// the Library page.
    case removeADeviceAfterLeavingThePeoplePane
    /// Core refuses a device's removal once the person who asked for it went
    /// back to the Library page.
    case failADeviceRemovalAfterLeavingThePeoplePane
    /// Core refuses a person's save once Cancel closed the editor.
    case failAPersonSaveAfterClosingTheEditor
    /// **Rename** in Rename Library.
    case submitALibraryRename
}

extension WorkBudgets {
    static let answerPictureChangesInTurnExceptions = exceptions(
        of: .leaving(.answerPictureChangesInTurn),
        [
            (
                "The first answer publishes the people without a picture, which redraws the page, and the second ends the page's change, which turns its rows' buttons on again.",
                [
                    "MacBackButton": [.body: 3],
                    "MacBoxRows": [.body: 9],
                    "MacButton": [.body: 9],
                    "MacPageHeading": [.body: 3],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 17],
                    "MacSection": [.body: 8],
                    "MacSettingsPeople": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "PageLinkRow": [.body: 6],
                    "PictureRow": [.body: 3],
                    "SettingsFormSection": [.body: 9],
                ]
            )
        ]
    )

    static let failARoleChangeAsTheLibraryClosesExceptions = exceptions(
        of: .leaving(.failARoleChangeAsTheLibraryCloses),
        [
            (
                "The main window shows the closing screen and then the welcome chooser, and the Settings window shows that no library is open and then takes the app's new UI store.",
                [
                    "MainWindowRoot": [.body: 2],
                    "SettingsWindowRoot": [.body: 2],
                ]
            ),
            (
                "The chooser shows the first-run actions after the library and restore-code listings arrive.",
                ["Logo": [.body: 2], "MacWelcomeHome": [.body: 3]]
            ),
            (
                "The Settings window builds its alerts again with its content, each window's error alert reads the refusal as it arrives, and each window's alerts take the app's new UI store as the session ends.",
                [
                    "CutOffQuestionAlert": [.body: 3],
                    "ErrorAlert": [.body: 5],
                ]
            ),
        ]
    )

    static let leaveImportPaneWhileSavingKeyExceptions = exceptions(
        of: .leaving(.leaveImportPaneWhileSavingKey),
        [
            (
                "The click on Appearance opens that pane, whose Detail picker runs again once its sketches report where they are, which places the radio buttons that assistive technology reads.",
                [
                    "MacPictureChoice": [.body: 2]
                ]
            )
        ]
    )

    static let leaveAutomationPaneWhileSavingExceptions = exceptions(
        of: .leaving(.leaveAutomationPaneWhileSaving),
        [
            (
                "The click on Appearance opens that pane, whose Detail picker runs again once its sketches report where they are, which places the radio buttons that assistive technology reads.",
                [
                    "MacPictureChoice": [.body: 2]
                ]
            )
        ]
    )

    static let switchMcpWhileRotatingTokenExceptions = exceptions(
        of: .leaving(.switchMcpWhileRotatingToken),
        [
            (
                "The pane redraws as Rotate token turns its buttons off, as the switch draws its new value, as the token's write ends with the line that says so, and as the save ends. The switch draws on, off as the save returns before the stored setting arrives, and on as it does.",
                [
                    "AutomationSettingsContent": [.body: 5],
                    "MacBoxRows": [.body: 12],
                    // Repeats count 18 or 20.
                    "MacButton": [.body: 20],
                    "MacFieldRow": [.body: 5],
                    // Repeats count 10 or 11.
                    "MacRow": [.body: 11],
                    "MacSection": [.body: 10],
                    "MacSwitch": [.body: 3],
                    "SettingsFormSection": [.body: 12],
                    "SettingsPane": [.body: 5],
                ]
            )
        ]
    )

    static let closeSaveFormatWhileRenamingExceptions = exceptions(
        of: .leaving(.closeSaveFormatWhileRenaming),
        [
            (typedFormatNameReason, ["BoxedField": [.body: 2]]),
            (
                "Typing the name and pressing Return redraws the editor as the name's write starts, and Done closes the sheet, which returns focus to the form's controls.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                ]
            ),
        ]
    )

    static let closeSaveFormatAsTheNameIsRefusedExceptions = exceptions(
        of: .leaving(.closeSaveFormatAsTheNameIsRefused),
        [
            (typedFormatNameReason, ["BoxedField": [.body: 2]]),
            (
                "Typing the name and pressing Return redraws the editor, and Done closes its sheet while the alert shows on it and then again on the window, so the window under them takes and loses the keys each time.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                ]
            ),
        ]
    )

    static let openSettingsPageWhileRenamingExceptions = exceptions(
        of: .leaving(.openSettingsPageWhileRenaming),
        [
            (typedFormatNameReason, ["BoxedField": [.body: 2]]),
            (
                "Typing the name and pressing Return redraws the editor, and the Library page that opens draws its rows again as its reads answer and as the editor's sheet and the alert take and leave the window's keys.",
                [
                    "LibraryNameValue": [.body: 2],
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 7],
                    "MacButton": [.body: 5],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 2],
                    "MacRow": [.body: 7],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "RatingSystemsSection": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SettingsFormSection": [.body: 5],
                ]
            ),
        ]
    )

    static let closeInviteCodeWhileCancellingExceptions = exceptions(
        of: .leaving(.closeInviteCodeWhileCancelling),
        [
            (
                "Cancel invite turns the sheet's buttons off as the cancel starts, and Done closes the sheet.",
                [
                    "MacButton": [.body: 2],
                    "MacInvite": [.body: 2],
                    "MacSettingsInviteCode": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                ]
            )
        ]
    )

    static let leavePeoplePaneWhileInvitingExceptions = exceptions(
        of: .leaving(.leavePeoplePaneWhileInviting),
        [
            (
                "Create invite turns Cancel and Create invite off as the creation starts, and the Activity panel's button opens the Subsonic pane, whose scroll view sizes itself to the pane's content.",
                [
                    "ContentSizedScrollView": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "MacButton": [.body: 5],
                    "MacSettingsInvite": [.body: 2],
                    "MacSettingsInviteContent": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                ]
            )
        ]
    )

    static let leavePeoplePaneWhileRenamingExceptions = exceptions(
        of: .leaving(.leavePeoplePaneWhileRenaming),
        [
            (
                "Save turns the name field, Cancel and Save off as the rename starts, and the Activity panel's button opens the Subsonic pane, whose scroll view sizes itself to the pane's content.",
                [
                    "ContentSizedScrollView": [.body: 2],
                    "FieldColumn": [.body: 2],
                    "IconHoverButtonStyle.Hovering": [.body: 2],
                    "MacButton": [.body: 3],
                    "MacSettingsYourName": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                ]
            )
        ]
    )

    static let leavingExceptions: [[Exception]] = [
        leaveImportPaneWhileSavingKeyExceptions,
        leaveAutomationPaneWhileSavingExceptions,
        switchMcpWhileRotatingTokenExceptions,
        closeSaveFormatWhileRenamingExceptions,
        closeSaveFormatAsTheNameIsRefusedExceptions,
        openSettingsPageWhileRenamingExceptions,
        closeInviteCodeWhileCancellingExceptions,
        leavePeoplePaneWhileInvitingExceptions,
        leavePeoplePaneWhileRenamingExceptions,
        answerPictureChangesInTurnExceptions,
        failARoleChangeAsTheLibraryClosesExceptions,
    ]

    static let leavingTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .leaving(.openSettingsPageWhileRenaming),
            turns: 3,
            reason:
                "the Library page lays out as it opens, as the library's name arrives and as the rating systems arrive"
        ),
        TurnException(
            interaction: .leaving(.switchMcpWhileRotatingToken),
            turns: 3,
            reason:
                "the switch draws its new value, the token's write adds the line that says it was copied, and the save's status read answers"
        ),
        TurnException(
            interaction: .leaving(.failARoleChangeAsTheLibraryCloses),
            turns: 4,
            reason:
                "The window shows the closing screen, the alert shows the refusal, the welcome chooser replaces the closing screen and fits the chooser's size."
        ),
    ]
}
