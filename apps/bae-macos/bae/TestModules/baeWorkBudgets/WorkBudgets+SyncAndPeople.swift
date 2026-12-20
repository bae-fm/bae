import BaeKitViews

/// Actions the person can take on the Library pane's Sync page.
enum SyncPageInteraction: Hashable, Sendable {
    /// A click on Sync in the Library pane opens the Sync page.
    case openSyncPage
    /// Show on the Sync page shows the whole restore code.
    case showRestoreCode
    /// Retry now under a waiting status asks core to sync again.
    case retrySyncNow
    /// Replace key… opens the S3 key sheet.
    case openS3KeySheet
    /// Library in the page's heading goes back to the Library pane.
    case leaveSyncPage
}

/// Actions the person can take on the Library pane's People and devices page.
enum PeoplePageInteraction: Hashable, Sendable {
    /// A click on People and devices opens its page.
    case openPeopleAndDevices
    /// Change… beside the person's name opens the rename sheet.
    case openRenameProfile
    /// Invite… opens the invite sheet.
    case openInviteSheet
    /// A click on a person's row opens their page.
    case openPerson
    /// The Devices row opens the person's devices.
    case openDevices
    /// Add device… asks for a pairing and opens its sheet.
    case openAddDevice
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
}

extension WorkBudgets {
    static let syncPageExceptions: [[Exception]] = [
        exceptions(
            of: .syncPage(.openS3KeySheet),
            [
                (
                    "the sheet's key fields draw again as the keyboard focus moves into the first field",
                    [
                        "BoxedField": [.body: 4],
                        "FieldColumn": [.body: 2],
                        "MacS3KeyFields": [.body: 2],
                        "MacTextField": [.body: 4],
                    ]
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
    ]

    static let peoplePageTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .peoplePage(.openPerson),
            turns: 4,
            reason:
                "the navigation inside the page builds the person's page as it replaces the people"
        ),
        TurnException(
            interaction: .peoplePage(.openAddDevice),
            turns: 3,
            reason:
                "the page draws once more as the sheet attaches, and the sheet's views draw again as the pairing arrives"
        ),
        TurnException(
            interaction: .peoplePage(.saveProfileName),
            turns: 4,
            reason:
                "the sheet closes, the page draws again as the sheet leaves it, and the new name lays out when it arrives; four runs took 3, 4, 4 and 5 turns, as the rename's answers came in one turn or in turns of their own"
        ),
        TurnException(
            interaction: .peoplePage(.changeHistorySharing),
            turns: 3,
            reason:
                "the menu closes on the choice, then the page lays out the chosen sharing and again when the new sharing's answer arrives"
        ),
        TurnException(
            interaction: .peoplePage(.removePerson),
            turns: 3,
            reason:
                "the question closes, the page goes back to the people, and the people lay out again as the removal's answers arrive"
        ),
        TurnException(
            interaction: .peoplePage(.dismissAdminChange),
            turns: 4,
            reason:
                "the change leaves the list, then the section closes once the list reads no change; repeats lay these out in 2, 3 or 4 turns as the fake's answers come in the same turn or in turns of their own"
        ),
    ]

    /// Why the People page's sections, rows and buttons run their body again
    /// in the page's changes.
    private static let pageReruns =
        "the page runs again for each change it shows, and its heading, sections, rows and buttons run again with it"

    static let peoplePageExceptions: [[Exception]] = [
        exceptions(
            of: .peoplePage(.openInviteSheet),
            [
                (
                    "the sheet's rows and fields draw again as the keyboard focus moves into the sheet",
                    [
                        "BoxedField": [.body: 3],
                        "FieldBox": [.body: 4],
                        "FieldBoxRow": [.body: 8],
                        "MacInviteFields": [.body: 2],
                        "MacSegmentedControl": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openPerson),
            [
                (
                    "the navigation inside the page builds the person's page as it replaces the people",
                    [
                        "MacPageHeading": [.body: 2],
                        "PeopleAndDevicesPage": [.body: 2],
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
                        "AddDevicePairingSheet": [.body: 3],
                        "AddDeviceSheetContent": [.body: 3],
                        "MacDisclosure": [.body: 2],
                        "MacSheet": [.body: 2],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.saveProfileName),
            [
                (
                    "\(pageReruns); the sheet's fields draw again as Save closes the sheet, and the page draws the new name when it arrives; in one of six runs the page's heading ran again with it",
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
                        "PeopleAndDevicesPage": [.body: 2],
                        "PictureRow": [.body: 2],
                        "RenameProfileSheet": [.body: 2],
                        "SettingsFormSection": [.body: 7],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.changeHistorySharing),
            [
                (
                    "\(pageReruns); the menu's choice and then the new sharing's answer each change what Listening history shows; in one of three runs the answer came in a turn of its own and the page ran once more",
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
                        "PeopleAndDevicesPage": [.body: 4],
                        "PictureRow": [.body: 4],
                        "SettingsFormSection": [.body: 11],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.askToRemoveDevice),
            [
                (
                    "the page's disclosure draws again as the device's menu closes and the question attaches",
                    [
                        "MacDisclosure": [.body: 2]
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.removeDevice),
            [
                (
                    "\(pageReruns); the question closes, and the devices draw again as the removed device leaves the list and Changes from this Mac shows the removal",
                    [
                        "MacBackButton": [.body: 3],
                        "MacBoxRows": [.body: 9],
                        "MacButton": [.body: 5],
                        "MacDisclosure": [.body: 3],
                        "MacPageHeading": [.body: 3],
                        "MacSection": [.body: 5],
                        "MacSheetFooter": [.body: 3],
                        "PeopleAndDevicesPage": [.body: 3],
                        "SettingsFormSection": [.body: 9],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.changeRole),
            [
                (
                    "\(pageReruns); the person's page draws the new role and its Make member button when the role's answer arrives",
                    [
                        "MacBackButton": [.body: 3],
                        "MacBoxRows": [.body: 12],
                        "MacButton": [.body: 7],
                        "MacIconButton": [.body: 3],
                        "MacMenuOpener": [.body: 3],
                        "MacMoreMenu": [.body: 3],
                        "MacPageHeading": [.body: 3],
                        "MacRow": [.body: 12],
                        "MacSection": [.body: 8],
                        "PeopleAndDevicesPage": [.body: 3],
                        "SettingsFormSection": [.body: 12],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.askToRemovePerson),
            [
                (
                    "the page's disclosure draws again as the question attaches over the person's page",
                    [
                        "MacDisclosure": [.body: 2]
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.removePerson),
            [
                (
                    "\(pageReruns); the question closes, the page goes back to the people, and the people and Changes from this Mac draw again as the removal's answers arrive; in one of five runs those answers came in a turn of their own and the page ran once more",
                    [
                        "AdminChangesSection": [.body: 2],
                        "MacBackButton": [.body: 5],
                        "MacBoxRows": [.body: 11],
                        "MacButton": [.body: 13],
                        "MacPageHeading": [.body: 5],
                        "MacPopUpButton": [.body: 5],
                        "MacRow": [.body: 23],
                        "MacSection": [.body: 12],
                        "MacSheetFooter": [.body: 4],
                        "PageLinkRow": [.body: 6],
                        "PeopleAndDevicesPage": [.body: 5],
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
                    "Changes from this Mac, its box and the form's sections draw again as the dismissed change leaves the list and the section closes",
                    [
                        "AdminChangesSection": [.body: 3],
                        "MacBoxRows": [.body: 8],
                        "SettingsFormSection": [.body: 8],
                    ]
                )
            ]
        ),
    ]

    static let syncAndPeopleTurnExceptions = peoplePageTurnExceptions

    static let syncAndPeopleExceptions =
        syncPageExceptions + peoplePageExceptions
}
