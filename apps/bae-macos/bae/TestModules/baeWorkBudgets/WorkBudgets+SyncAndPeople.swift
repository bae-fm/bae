import BaeKitViews

/// Actions the person can take on the Library pane's Sync page.
enum SyncPageInteraction: Hashable, Sendable {
    /// A click on Sync in the Library pane opens the Sync page.
    case openSyncPage
    /// Show on the Sync page shows the whole restore code.
    case showRestoreCode
    /// Retry now under a waiting status asks core to sync again.
    case retrySyncNow
    /// Open System Settings… under a status opens the page of System
    /// Settings with what is off.
    case openSystemSettings
    /// Open System Settings… when the settings do not open says so under the
    /// button.
    case openSystemSettingsRefused
    /// Sign in to Dropbox… under a signed-out status signs in again and
    /// reconnects the library's storage.
    case signInToStorage
    /// Reset from cloud… on the Sync page opens the reset screen in the
    /// library's window.
    case openResetScreen
    /// Replace key… opens the S3 key sheet.
    case openS3KeySheet
    /// Open in browser opens the folder's page.
    case openFolderPage
    /// Open in browser when no app opens the folder's page says so under the
    /// button.
    case openFolderPageRefused
    /// Open in browser on a folder whose web address isn't a URL says under
    /// the button that something went wrong.
    case openBrokenFolderPage
    /// Dismiss on the line of a saved key takes the line away.
    case dismissKeyLine
    /// Details on the line of a failed key opens its causes.
    case openKeyFailureDetails
    /// Library in the page's heading goes back to the Library pane.
    case leaveSyncPage
    /// A countdown under the status counts down as time passes.
    case countDown
    /// Cancel on the S3 key sheet closes it.
    case closeS3KeySheet
    /// Dismiss on the notice of a setup that ended undone takes it away.
    case dismissUndoneSetup
    /// A sign-in that fails once core stopped offering its fix says why.
    case signInRefused
    /// Enter restore code… closes the library and asks for the code in the
    /// library's window.
    case enterRestoreCode
    /// Back on the screen that asks for the restore code opens the library
    /// again.
    case leaveRestoreScreen
    /// Reset on the question of Reset from cloud closes the library, resets
    /// it and opens it again.
    case resetFromCloud
    /// A choice under Available on is the network devices connect on.
    case changeServedNetwork
    /// Return in the port field saves the port.
    case changeServingPort
    /// Return on a number that is no port says which ones are.
    case refuseServingPort
    /// Return on a port that core fails to save says so over the window.
    case failServingPort
    /// Return in the external address field saves the address.
    case changeExternalAddress
    /// Return on text that is no address says what one looks like.
    case refuseExternalAddress
    /// A click out of the external address field, whose text is no address,
    /// says what one looks like.
    case leaveRefusedExternalAddress
    /// Retry under a failure to listen for devices asks core to try again.
    case retryServing
}

/// Actions the person can take on the Library pane's People and devices page.
enum PeoplePageInteraction: Hashable, Sendable {
    /// A click on People and devices opens its page.
    case openPeopleAndDevices
    /// Change… beside the person's name opens the rename sheet.
    case openRenameProfile
    /// Invite… opens the invite sheet.
    case openInviteSheet
    /// Invite… with no recorded storage says so on the page.
    case openInviteWithNoStorage
    /// A click on a person's row opens their page.
    case openPerson
    /// The Devices row opens the person's devices.
    case openDevices
    /// A click on Removed devices opens their list.
    case openRemovedDevices
    /// Add device… asks for a pairing and opens its sheet.
    case openAddDevice
    /// Done on Add a device closes the sheet, which ends the pairing.
    case closeAddDevice
    /// Escape on Add a device closes the sheet, which ends the pairing.
    case escapeAddDevice
    /// Add on a new device's request approves it.
    case approveDevice
    /// Done on an invite's code closes the sheet, which ends the invite's
    /// read and its sync.
    case closeInviteCode
    /// Escape on an invite's code closes the sheet, which ends the invite's
    /// read and its sync.
    case escapeInviteCode
    /// Save in the rename sheet renames the person.
    case saveProfileName
    /// A choice under Listening history sets who sees the person's plays.
    case changeHistorySharing
    /// Remove… in a device's menu asks before it removes the device.
    case askToRemoveDevice
    /// Remove on the question removes the device.
    case removeDevice
    /// Make admin or Make member on a person's page changes their role.
    case changeRole
    /// Remove from library… asks before it removes the person.
    case askToRemovePerson
    /// Remove on the question removes the person.
    case removePerson
    /// Dismiss on a finished change takes it out of Changes from this Mac.
    case dismissAdminChange
    /// Dismiss on a refused invite's notice takes the notice out of People.
    case dismissRefusedInvite
    /// Details on a held invite's sheet opens the error behind its reason.
    case showHeldInviteDetails
    /// Retry under a failed read of the people reads them again.
    case retryPeopleRead
    /// Choose… in the Picture row opens the file panel, and the picked file
    /// becomes the person's picture.
    case choosePicture
    /// Remove in the Picture row clears the person's picture.
    case removePicture
    /// Decline on a new device's request refuses it and closes the sheet.
    case declineDevice
    /// The row of an invite whose request the person closed opens it again.
    case openClosedRequest
    /// Try again on the alert of a refused cut-off asks core again.
    case retryCutOffConfirmation
    /// An invite's row, whose read then fails, opens its sheet.
    case openUnreadableInvite
    /// Cancel invite on the question, then the invite's read and the cancel
    /// both fail.
    case failCancelAndReadOfInvite
    /// Close on a join request leaves it out of the read of the waiting
    /// request.
    case closeJoinRequest
    /// Decline on a join request declines it.
    case declineJoinRequest
    /// Approve on a join request approves it.
    case approveJoinRequest
    /// Return in the invite form's email field makes the invite.
    case createInviteWithReturn
    /// Create invite, which core refuses.
    case refuseInvite
    /// Create invite makes the invite and opens its code.
    case createInvite
    /// Use my key instead hides the key fields.
    case useMyKey
    /// Use their own key instead shows the key fields again.
    case useTheirKey
    /// Copy code copies the invite's code.
    case copyInviteCode
    /// Cancel invite asks before it cancels.
    case askToCancelInvite
    /// Keep on the question keeps the invite.
    case keepInvite
    /// Cancel invite on the question cancels the invite.
    case cancelInvite
}

extension WorkBudgets {
    static let syncPageExceptions: [[Exception]] = [
        exceptions(
            of: .syncPage(.leaveRefusedExternalAddress),
            [
                (
                    "the address field runs as it loses the focus and as core's answer marks it, and the port field as it takes the focus",
                    ["CommittedTextField": [.body: 4]]
                )
            ]
        ),
        exceptions(
            of: .syncPage(.leaveSyncPage),
            [
                (
                    "the Library pane's icon face draws once more as the pane takes the window back",
                    ["BoxedIconFace": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .syncPage(.openKeyFailureDetails),
            [
                (
                    "the Details button redraws for its pressed state and release",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .syncPage(.dismissUndoneSetup),
            [
                (
                    "Dismiss turns off while its call runs, and the section's rows run again as the notice leaves",
                    [
                        "MacBoxRows": [.body: 6],
                        "SettingsFormSection": [.body: 6],
                    ]
                )
            ]
        ),
        exceptions(
            of: .syncPage(.enterRestoreCode),
            [
                (
                    "The main window shows the closing screen and then the screen that asks for the code, and the Settings window shows that no library is open and then takes the app's new UI store.",
                    [
                        "MainWindowRoot": [.body: 2],
                        "SettingsWindowRoot": [.body: 2],
                    ]
                ),
                (
                    "The Settings window builds its alerts again with its content, and each window's alerts take the app's new UI store as the session ends.",
                    [
                        "CutOffQuestionAlert": [.body: 3],
                        "ErrorAlert": [.body: 3],
                    ]
                ),
                (
                    "the code field draws again as it takes the keyboard and shows it has it",
                    ["CodeField": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .syncPage(.leaveRestoreScreen),
            [
                (
                    "The main window shows the opening screen and then the library.",
                    ["MainWindowRoot": [.body: 2]]
                ),
                (
                    "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                    ["MacLibraryAlbums": [.body: 2]]
                ),
                (
                    "The Settings window opens on Appearance, whose Detail picker runs again once its sketches report where they are, which places the radio buttons that assistive technology reads.",
                    ["MacPictureChoice": [.body: 2]]
                ),
            ]
        ),
        exceptions(
            of: .syncPage(.resetFromCloud),
            [
                (
                    "The main window shows the closing screen, then the resetting screen, then the opening screen, then the library.",
                    [
                        "MainWindowRoot": [.body: 4],
                        "WelcomeListingsScope": [.body: 2],
                        "MacWelcomeWindow": [.body: 2],
                        "MacWelcomeOpeningContainer": [.body: 3],
                        "MacWelcomeOpening": [.body: 3],
                        "MacProgressContainer": [.body: 6],
                        "MacSpinner": [.body: 3],
                    ]
                ),
                (
                    "The Settings window shows that no library is open, then takes the app's new UI store, then shows the library that opens.",
                    ["SettingsWindowRoot": [.body: 3]]
                ),
                (
                    "The Settings window builds its alerts again with its content, and each window's alerts take the app's new UI store as the session ends.",
                    [
                        "CutOffQuestionAlert": [.body: 4],
                        "ErrorAlert": [.body: 4],
                    ]
                ),
                (
                    "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                    ["MacLibraryAlbums": [.body: 2]]
                ),
                (
                    "The Settings window opens on Appearance, whose Detail picker runs again once its sketches report where they are, which places the radio buttons that assistive technology reads.",
                    ["MacPictureChoice": [.body: 2]]
                ),
            ]
        ),
    ]

    static let syncPageTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .syncPage(.enterRestoreCode),
            turns: 3,
            reason:
                "the window shows the closing screen, then the screen that asks for the code, and fits its size"
        ),
        TurnException(
            interaction: .syncPage(.leaveRestoreScreen),
            turns: 4,
            reason:
                "the window shows the opening screen, then lays out the library as its reads answer"
        ),
        TurnException(
            interaction: .syncPage(.resetFromCloud),
            turns: 7,
            reason:
                "the window shows the closing screen, then the resetting screen, then the opening screen, then lays out the library as its reads answer"
        ),
    ]

    static let peoplePageTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .peoplePage(.openAddDevice),
            turns: 3,
            reason:
                "the page draws once more as the sheet attaches, and the sheet's views draw again as the pairing arrives"
        ),
        TurnException(
            interaction: .peoplePage(.failCancelAndReadOfInvite),
            turns: 4,
            reason:
                "the question closes as the cancel starts, the read's failure takes the code's place, and the cancel's failure joins it, each answer in its own turn"
        ),
        TurnException(
            interaction: .peoplePage(.createInviteWithReturn),
            turns: 3,
            reason: createInviteTurns
        ),
        TurnException(
            interaction: .peoplePage(.createInvite),
            turns: 3,
            reason: createInviteTurns
        ),
    ]

    private static let createInviteTurns =
        "the form turns its controls off as the creation starts, the code's sheet takes its place as the invite is made, and draws the invite as its read answers"

    /// Why the form and the code's sheet run their body again as Create
    /// invite makes an invite.
    private static let createInviteReruns:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                createInviteTurns,
                [
                    "MacButton": [.body: 4],
                    "MacSettingsInvite": [.body: 2],
                    "MacSettingsInviteCode": [.body: 2],
                    "MacSettingsInviteContent": [.body: 2],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                ]
            )
        ]

    /// Why the page runs again as Approve or Decline answers a join request.
    private static let answerRequestReruns:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "\(pageReruns); the request's sheet turns its controls off until the answer comes, and the page draws again as the waiting request leaves its read",
                [
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 12],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 15],
                    "MacSection": [.body: 6],
                    "MacSettingsPeople": [.body: 3],
                    "MacSheetFooter": [.body: 4],
                    "PageLinkRow": [.body: 6],
                    "PictureRow": [.body: 3],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]

    /// Why the People page's sections, rows and buttons run their body again
    /// in the page's changes.
    private static let pageReruns =
        "the page runs again for each change it shows, and its heading, sections, rows and buttons run again with it"

    /// Why the invite form's views run their body again as its sheet opens,
    /// from People or from the person's menu.
    private static let inviteSheetReruns:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the access key ID field draws its focus ring as the keyboard focus moves into it",
                ["BoxedField": [.body: 3]]
            ),
            (
                "the sheet's rows and fields draw again as the keyboard focus moves into the sheet",
                [
                    "FieldBox": [.body: 4],
                    "FieldBoxRow": [.body: 8],
                    "MacInviteFields": [.body: 2],
                    "MacSegmentedControl": [.body: 4],
                ]
            ),
        ]

    static let peoplePageExceptions: [[Exception]] = [
        exceptions(of: .peoplePage(.openInviteSheet), inviteSheetReruns),
        exceptions(
            of: .mainWindow(.openInviteFromPersonMenu),
            inviteSheetReruns
        ),
        exceptions(
            of: .peoplePage(.createInviteWithReturn),
            createInviteReruns
        ),
        exceptions(of: .peoplePage(.createInvite), createInviteReruns),
        exceptions(
            of: .peoplePage(.refuseInvite),
            [
                (
                    "the form turns Cancel and Create invite off as the creation starts, and turns them on again as the refusal arrives and shows why",
                    [
                        "MacButton": [.body: 3],
                        "MacSettingsInvite": [.body: 2],
                        "MacSettingsInviteContent": [.body: 2],
                        "MacSheet": [.body: 2],
                        "MacSheetFooter": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.useMyKey),
            [
                (
                    "the note takes the key fields' place, and the sheet's rows draw again as the keyboard focus leaves with the removed access key ID field",
                    [
                        "FieldBox": [.body: 2],
                        "FieldBoxRow": [.body: 4],
                        "MacInviteFields": [.body: 2],
                        "MacSegmentedControl": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.cancelInvite),
            [
                (
                    "the question closes, the sheet turns Cancel invite off as the cancel starts, and draws again as the invite's read answers none and the cancel returns, before the sheet closes",
                    [
                        "MacButton": [.body: 6],
                        "MacInvite": [.body: 2],
                        "MacSettingsInviteCode": [.body: 4],
                        "MacSheet": [.body: 2],
                        "MacSheetFooter": [.body: 3],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.closeJoinRequest),
            [
                (
                    "\(pageReruns); the page notes the closed request, and draws again as the read of the waiting request answers without it",
                    [
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 9],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 10],
                        "MacSection": [.body: 4],
                        "MacSettingsPeople": [.body: 2],
                        "MacSheetFooter": [.body: 3],
                        "PageLinkRow": [.body: 4],
                        "PictureRow": [.body: 2],
                        "SettingsFormSection": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.declineJoinRequest),
            answerRequestReruns
        ),
        exceptions(
            of: .peoplePage(.approveJoinRequest),
            answerRequestReruns
        ),
        exceptions(
            of: .peoplePage(.openPerson),
            [
                (
                    "the navigation inside the page builds the person's page as it replaces the people",
                    [
                        "MacPageHeading": [.body: 2],
                        "MacSettingsPeople": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openAddDevice),
            [
                (
                    "the sheet draws once more as it attaches, and its views draw again as the pairing arrives",
                    [
                        "MacSettingsAddDevice": [.body: 3],
                        "MacSettingsAddDeviceContent": [.body: 3],
                        "MacSheet": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.saveProfileName),
            [
                (
                    "\(pageReruns); the sheet turns its controls off as Save starts, and the sheet's title and the page draw the new name when it arrives, before the save returns and the sheet closes; in one of six runs the page's heading ran again with it",
                    [
                        "FieldColumn": [.body: 2],
                        "MacBackButton": [.body: 2],
                        "MacBoxRows": [.body: 7],
                        "MacButton": [.body: 9],
                        "MacPageHeading": [.body: 2],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 13],
                        "MacSection": [.body: 6],
                        "MacSheet": [.body: 2],
                        "MacSheetFooter": [.body: 4],
                        "MacTextField": [.body: 2],
                        "PageLinkRow": [.body: 4],
                        "MacSettingsPeople": [.body: 2],
                        "PictureRow": [.body: 2],
                        "MacSettingsYourName": [.body: 2],
                        "SettingsFormSection": [.body: 7],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.changeHistorySharing),
            [
                (
                    "\(pageReruns); the page is busy until the change's answer comes, and Listening history shows the new sharing in the turn after it",
                    [
                        "MacBackButton": [.body: 4],
                        "MacBoxRows": [.body: 11],
                        "MacButton": [.body: 13],
                        "MacPageHeading": [.body: 4],
                        "MacPopUpButton": [.body: 4],
                        "MacRow": [.body: 23],
                        "MacSection": [.body: 10],
                        "MacSheetFooter": [.body: 4],
                        "PageLinkRow": [.body: 8],
                        "MacSettingsPeople": [.body: 4],
                        "PictureRow": [.body: 4],
                        "SettingsFormSection": [.body: 11],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.removeDevice),
            [
                (
                    "\(pageReruns); the question closes, the page is busy until the removal's answer comes, and the devices draw again as the removed device leaves the list in the turn after it",
                    [
                        "MacBackButton": [.body: 4],
                        "MacBoxRows": [.body: 11],
                        "MacButton": [.body: 7],
                        "MacIconButton": [.body: 2],
                        "MacMenuOpener": [.body: 2],
                        "MacMoreMenu": [.body: 2],
                        "MacPageHeading": [.body: 4],
                        "MacRow": [.body: 5],
                        "MacSection": [.body: 6],
                        "MacSheetFooter": [.body: 4],
                        "MacSettingsPeople": [.body: 4],
                        "SettingsFormSection": [.body: 11],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.changeRole),
            [
                (
                    "\(pageReruns); the person's page is busy until the change's answer comes, and draws the new role and its Make member button in the turn after it",
                    [
                        "MacBackButton": [.body: 3],
                        "MacBoxRows": [.body: 15],
                        "MacButton": [.body: 9],
                        "MacIconButton": [.body: 4],
                        "MacMenuOpener": [.body: 4],
                        "MacMoreMenu": [.body: 4],
                        "MacPageHeading": [.body: 3],
                        "MacRow": [.body: 15],
                        "MacSection": [.body: 10],
                        "MacSettingsPeople": [.body: 4],
                        "SettingsFormSection": [.body: 15],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.removePerson),
            [
                (
                    "\(pageReruns); the question closes, the page goes back to the people and is busy until the removal's answer comes, and the people draw again as the removed person leaves them in the turn after it",
                    [
                        "AdminChangesSection": [.body: 2],
                        "MacBackButton": [.body: 5],
                        "MacBoxRows": [.body: 12],
                        "MacButton": [.body: 13],
                        "MacPageHeading": [.body: 5],
                        "MacPopUpButton": [.body: 5],
                        "MacRow": [.body: 24],
                        "MacSection": [.body: 12],
                        "MacSheetFooter": [.body: 4],
                        "PageLinkRow": [.body: 7],
                        "MacSettingsPeople": [.body: 5],
                        "PictureRow": [.body: 4],
                        "SettingsFormSection": [.body: 13],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.dismissAdminChange),
            [
                (
                    "Changes from this Mac, its box and the form's sections draw again as Dismiss turns off until the dismissal's answer comes and on again when it does, and as the dismissed change leaves the list and the section closes in the turn after it",
                    [
                        "AdminChangeRow": [.body: 2],
                        "AdminChangesSection": [.body: 4],
                        "MacBoxRows": [.body: 11],
                        "MacButton": [.body: 5],
                        "MacRow": [.body: 2],
                        "MacSection": [.body: 2],
                        "SettingsFormSection": [.body: 11],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.choosePicture),
            [
                (
                    "\(pageReruns); the page is busy until the write's answer comes, and the picture and its Remove show once the people are read again; in one of seven runs the page's sections drew once less",
                    [
                        "MacBoxRows": [.body: 6],
                        "MacButton": [.body: 11],
                        "MacPopUpButton": [.body: 3],
                        "MacRow": [.body: 15],
                        "MacSection": [.body: 6],
                        "MacSettingsPeople": [.body: 3],
                        "MacSheetFooter": [.body: 3],
                        "PageLinkRow": [.body: 6],
                        "PictureRow": [.body: 3],
                        "SettingsFormSection": [.body: 6],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.removePicture),
            [
                (
                    "\(pageReruns); the page is busy until the write's answer comes, and its failure then shows above the lists, which move down",
                    [
                        "MacBoxRows": [.body: 5],
                        "MacButton": [.body: 11],
                        "MacPopUpButton": [.body: 3],
                        "MacRow": [.body: 10],
                        "MacSection": [.body: 5],
                        "MacSettingsPeople": [.body: 2],
                        "MacSheetFooter": [.body: 2],
                        "PageLinkRow": [.body: 4],
                        "PictureRow": [.body: 2],
                        "SettingsFormSection": [.body: 5],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openClosedRequest),
            [
                (
                    "\(pageReruns); the page draws again as it forgets that the request was closed, and the request's sheet opens once the read answers",
                    [
                        "InviteRow": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 9],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 12],
                        "MacSection": [.body: 4],
                        "MacSettingsPeople": [.body: 2],
                        "MacSheetFooter": [.body: 3],
                        "PageLinkRow": [.body: 6],
                        "PictureRow": [.body: 2],
                        "SettingsFormSection": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.retryCutOffConfirmation),
            [
                (
                    "the alert closes, the page is busy until the answer comes, and the next refusal's alert then shows",
                    [
                        "CutOffQuestionAlert": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 2],
                        "MacSection": [.body: 2],
                        "MacSettingsPeople": [.body: 2],
                        "MacSheetFooter": [.body: 2],
                        "SettingsFormSection": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.showHeldInviteDetails),
            [
                (
                    "the Details button redraws for its pressed state and release",
                    ["MacBorderlessButtonStyle.Face": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openUnreadableInvite),
            [
                (
                    "the sheet is empty until it starts the invite's read, and draws again as the read's failure arrives",
                    ["MacSettingsInviteCode": [.body: 2]]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.failCancelAndReadOfInvite),
            [
                (
                    "the sheet draws for the cancel it starts, for the read's failure, which takes the code's place, and for the cancel's failure beside it",
                    [
                        "MacInviteUnread": [.body: 2],
                        "MacSettingsInviteCode": [.body: 3],
                        "MacSheet": [.body: 3],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.dismissRefusedInvite),
            [
                (
                    "\(pageReruns); the page is busy until the dismissal's answer comes, and draws again as the notice leaves People in the turn after it",
                    [
                        "MacBorderlessButtonStyle.Face": [.body: 2],
                        "MacBoxRows": [.body: 6],
                        "MacButton": [.body: 11],
                        "MacPopUpButton": [.body: 3],
                        "MacRow": [.body: 17],
                        "MacSection": [.body: 6],
                        "MacSettingsPeople": [.body: 3],
                        "MacSheetFooter": [.body: 3],
                        "PageLinkRow": [.body: 6],
                        "PictureRow": [.body: 3],
                        "RefusedInviteRow": [.body: 2],
                        "SettingsFormSection": [.body: 6],
                    ]
                )
            ]
        ),
    ]

    static let syncAndPeopleTurnExceptions =
        syncPageTurnExceptions + peoplePageTurnExceptions

    static let syncAndPeopleExceptions =
        syncPageExceptions + peoplePageExceptions
}
