import BaeKitViews

/// Actions the person can take on the Library pane's Sync page.
enum SyncPageInteraction: Hashable, Sendable {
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
}

extension WorkBudgets {
    static let syncPageTurnExceptions: [TurnException] = []

    static let syncPageExceptions: [[Exception]] = [
        exceptions(
            of: .syncPage(.openS3KeySheet),
            [
                (
                    "the Sync page draws once more as the sheet attaches to it",
                    [
                        "MacBackButton": [.body: 3],
                        "MacPageHeading": [.body: 3],
                        "MacSection": [.body: 3],
                        "MacSyncStatus": [.body: 3],
                        "SyncSettingsPage": [.body: 3],
                    ]
                ),
                (
                    "the sheet's key fields draw again as the keyboard focus moves into the first field",
                    [
                        "BoxedField": [.body: 4],
                        "FieldColumn": [.body: 2],
                        "MacS3KeyFields": [.body: 2],
                        "MacTextField": [.body: 4],
                    ]
                ),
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
    ]

    static let peoplePageExceptions: [[Exception]] = [
        exceptions(
            of: .peoplePage(.openPeopleAndDevices),
            [
                (
                    "the navigation stack builds the page's views as it pushes the page, and the page draws them again as its people arrive",
                    [
                        "MacBackButton": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 6],
                        "MacPageHeading": [.body: 2],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 11],
                        "MacSection": [.body: 4],
                        "MacSheetFooter": [.body: 2],
                        "PageLinkRow": [.body: 4],
                        "PeopleAndDevicesDestination": [.body: 2],
                        "PeopleAndDevicesPage": [.body: 2],
                        "PictureRow": [.body: 2],
                        "SettingsFormSection": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openRenameProfile),
            [
                (
                    "the page draws once more as the sheet attaches, and the sheet's views draw again as the keyboard focus moves into the name field",
                    [
                        "MacBackButton": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 12],
                        "MacPageHeading": [.body: 2],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 10],
                        "MacSection": [.body: 4],
                        "MacSheet": [.body: 3],
                        "MacSheetFooter": [.body: 5],
                        "PageLinkRow": [.body: 4],
                        "PeopleAndDevicesDestination": [.body: 2],
                        "PeopleAndDevicesPage": [.body: 2],
                        "PictureRow": [.body: 2],
                        "RenameProfileSheet": [.body: 3],
                        "SettingsFormSection": [.body: 4],
                    ]
                )
            ]
        ),
        exceptions(
            of: .peoplePage(.openInviteSheet),
            [
                (
                    "the page draws once more as the sheet attaches, and the sheet's rows and fields draw again as the keyboard focus moves into the sheet",
                    [
                        "BoxedField": [.body: 3],
                        "FieldBox": [.body: 4],
                        "FieldBoxRow": [.body: 8],
                        "InvitePersonSheet": [.body: 3],
                        "InvitePersonSheetContent": [.body: 3],
                        "MacBackButton": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 15],
                        "MacInviteFields": [.body: 2],
                        "MacPageHeading": [.body: 2],
                        "MacPopUpButton": [.body: 2],
                        "MacRow": [.body: 10],
                        "MacSection": [.body: 4],
                        "MacSegmentedControl": [.body: 4],
                        "MacSheet": [.body: 3],
                        "MacSheetFooter": [.body: 5],
                        "PageLinkRow": [.body: 4],
                        "PeopleAndDevicesDestination": [.body: 2],
                        "PeopleAndDevicesPage": [.body: 2],
                        "PictureRow": [.body: 2],
                        "SettingsFormSection": [.body: 4],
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
                    "the page draws once more as the sheet attaches, and the sheet's views draw again as the pairing arrives",
                    [
                        "AddDevicePairingSheet": [.body: 5],
                        "AddDeviceSheetContent": [.body: 5],
                        "MacBackButton": [.body: 2],
                        "MacBoxRows": [.body: 4],
                        "MacButton": [.body: 8],
                        "MacDisclosure": [.body: 2],
                        "MacIconButton": [.body: 2],
                        "MacMenuOpener": [.body: 2],
                        "MacMoreMenu": [.body: 2],
                        "MacPageHeading": [.body: 2],
                        "MacRow": [.body: 2],
                        "MacSection": [.body: 2],
                        "MacSheet": [.body: 4],
                        "MacSheetFooter": [.body: 5],
                        "PeopleAndDevicesDestination": [.body: 2],
                        "PeopleAndDevicesPage": [.body: 2],
                        "SettingsFormSection": [.body: 4],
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
