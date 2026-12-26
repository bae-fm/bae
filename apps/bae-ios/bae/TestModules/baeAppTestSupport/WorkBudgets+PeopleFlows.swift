import BaeKitViews

/// The interactions with People and devices and the screens it opens.
enum PeopleInteraction {
    /// A tap on Remove picture, then back to the Library page before core
    /// refuses the removal.
    case leavePageWhileRemovingPicture
    /// A tap on Remove in the question of removing a device, then back to the
    /// Library page before core answers.
    case leavePageWhileRemovingADevice
    /// A tap on Create invite, then the form's sheet closes before core
    /// refuses the invite.
    case closeInviteFormWhileCreating
    /// A tap on People and devices on the Library page opens it.
    case openPeople
    /// Choosing Add device in the person's menu opens Add a device.
    case addDeviceFromMenu
    /// Choosing Invite someone in the person's menu opens the invite form.
    case inviteFromMenu
    /// A tap on Picture opens the system's photo picker.
    case openPhotoPicker
    /// A tap on Remove picture clears the person's picture.
    case removePicture
    /// A tap on Name opens the Your name sheet.
    case openYourName
    /// A tap on Save on Your name renames the person.
    case saveName
    /// A tap on Listening history opens its choices.
    case openListeningHistory
    /// A tap on a Listening history choice checks it.
    case chooseHistorySharing
    /// A tap on another person's row opens their page.
    case openPerson
    /// A tap on Make admin changes the person's role.
    case changeRole
    /// A tap on Remove from library asks first.
    case askToRemovePerson
    /// A tap on Remove in that question removes the person.
    case removePerson
    /// A tap on Devices opens Your devices.
    case openDevices
    /// A tap on Removed devices opens their list.
    case showRemovedDevices
    /// A tap on Add device on Your devices shows a code.
    case addDevice
    /// A tap on Add on a new device's request approves it.
    case approveDevice
    /// A tap on Decline on a new device's request declines it.
    case declineDevice
    /// Choosing Remove… in a device's menu asks first.
    case askToRemoveDevice
    /// A tap on Remove in that question removes the device.
    case removeDevice
    /// A tap on I cut off this device confirms the step at the provider.
    case confirmCutOff
    /// A tap on I cut off this device before the removal has synced says so.
    case confirmCutOffTooEarly
    /// A tap on I cut off this device while the device syncs says to wait.
    case confirmCutOffWhileSyncing
    /// A tap on Not yet closes the step at the provider.
    case putOffCutOff
    /// A tap on Retry confirms the step once the removal has synced.
    case retryCutOff
    /// A tap on Not yet closes the message that asks to retry.
    case putOffCutOffRetry
    /// A tap on Close closes the step left to another person.
    case closeProviderStep
    /// A tap on Keep in the question about an invite keeps it.
    case keepInvite
    /// A tap on Done on an invite's sheet closes it.
    case closeInvite
    /// A tap on Dismiss on a refused invite removes its notice.
    case dismissRefusedInvite
    /// A tap on Cancel in the question about a person keeps them.
    case keepPerson
    /// A tap on Cancel in the question about a device keeps it.
    case keepDevice
    /// A tap on Done on Add a device closes it.
    case closeAddDevice
    /// A tap on Details on Add a device, after its status could not be read,
    /// shows the cause.
    case showAddDeviceFailureDetails
    /// A tap on Invite opens the invite form.
    case openInviteForm
    /// A tap on Cancel closes the invite form.
    case cancelInviteForm
    /// A tap on a role on the invite form chooses it.
    case setInviteRole
    /// A tap on a length on the invite form chooses it.
    case setInviteLifetime
    /// A tap on Use my key instead says the person will use it.
    case useOwnInviteKey
    /// A tap on Use their own key instead asks for the person's key again.
    case useTheirInviteKey
    /// A tap on Create invite shows the new invite's code.
    case createInvite
    /// A tap on an open invite's row shows its code.
    case openInvite
    /// A tap on an open invite's row, when bae can't read the invite, says
    /// why.
    case openUnreadableInvite
    /// The invite's read answers after it failed, and the code shows.
    case readInviteAfterFailure
    /// A tap on Details on the sheet of an invite bae can't read opens the
    /// cause.
    case showUnreadInviteDetails
    /// A tap on Details on a held invite's sheet opens the error behind its
    /// reason.
    case showHeldInviteDetails
    /// A tap on Cancel invite asks first.
    case askToCancelInvite
    /// A tap on Cancel invite in that question cancels the invite.
    case cancelInvite
    /// A tap on Approve on a join request approves it.
    case approveJoinRequest
    /// A tap on Decline on a join request declines it.
    case declineJoinRequest
    /// A tap on Dismiss on a change from this device removes it.
    case dismissAdminChange
}

/// The exceptions to the default budgets for People and devices' flows.
extension WorkBudgets {
    static let openPeopleExceptions: [Exception] = exceptions(
        of: .people(.openPeople),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )

    static let addDeviceFromMenuExceptions: [Exception] = exceptions(
        of: .people(.addDeviceFromMenu),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
            (
                "the sheet shows a spinner as it is made and the code once the pairing has started",
                [
                    "IosSettingsAddDevice": [.body: 2],
                    "IosSheet": [.body: 3],
                ]
            ),
        ]
    )

    static let inviteFromMenuExceptions: [Exception] = exceptions(
        of: .people(.inviteFromMenu),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            )
        ]
    )

    static let saveNameExceptions: [Exception] = exceptions(
        of: .people(.saveName),
        [
            (
                "Save turns off while core writes the name, so the sheet runs again before it closes",
                [
                    "IosNameSheet": [.body: 2],
                    "IosSheet": [.body: 2],
                ]
            )
        ]
    )

    static let openListeningHistoryExceptions: [Exception] = exceptions(
        of: .people(.openListeningHistory),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )

    static let chooseHistorySharingExceptions: [Exception] = exceptions(
        of: .people(.chooseHistorySharing),
        [
            (
                "the screen checks the choice as it is tapped, runs as the people answer with it, and again as the write returns and drops the tapped choice, which the people's read now gives",
                [
                    "IosList": [.body: 3],
                    "IosRow": [.body: 9],
                    "IosScreen": [.body: 3],
                    "IosSection": [.body: 3],
                    "IosSettingsListeningHistory": [.body: 3],
                    "SettingsChoiceScreen": [.body: 3],
                    "SettingsChoiceSection": [.body: 3],
                ]
            )
        ]
    )

    static let openPersonExceptions: [Exception] = exceptions(
        of: .people(.openPerson),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "the page is made empty and fills with the person, their name in the bar, as the read answers",
                [
                    "IosScreen": [.body: 2],
                    "IosSettingsPerson": [.body: 2],
                ]
            ),
        ]
    )

    static let openDevicesExceptions: [Exception] = exceptions(
        of: .people(.openDevices),
        [
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )

    static let addDeviceExceptions: [Exception] = exceptions(
        of: .people(.addDevice),
        [
            (
                "the sheet shows a spinner as it is made and the code once the pairing has started",
                [
                    "IosSettingsAddDevice": [.body: 2],
                    "IosSheet": [.body: 3],
                ]
            )
        ]
    )

    static let openInviteExceptions: [Exception] = exceptions(
        of: .people(.openInvite),
        [
            (
                "the sheet is made empty and fills as the invite's read answers",
                [
                    "IosSettingsInviteCode": [.body: 2],
                    "IosSheet": [.body: 2],
                ]
            )
        ]
    )

    static let openUnreadableInviteExceptions: [Exception] = exceptions(
        of: .people(.openUnreadableInvite),
        [
            (
                "the sheet is made empty and says why as the invite's read fails",
                [
                    "IosSettingsInviteCode": [.body: 2],
                    "IosSheet": [.body: 2],
                ]
            )
        ]
    )

    static let createInviteExceptions: [Exception] = exceptions(
        of: .people(.createInvite),
        [
            (
                "Create invite turns off while core makes the invite",
                [
                    "IosSettingsInvite": [.body: 2]
                ]
            ),
            (
                "the new invite's sheet is made empty and fills as the invite's read answers",
                [
                    "IosSettingsInviteCode": [.body: 2]
                ]
            ),
            (
                "the form's sheet runs as Create invite turns off, and the invite's sheet as it fills",
                [
                    "IosSheet": [.body: 4]
                ]
            ),
        ]
    )

    static let removePictureExceptions: [Exception] = exceptions(
        of: .people(.removePicture),
        [
            (
                "the picture's rows turn off while core clears it, turn on again at core's answer, and draw the person without a picture as the people answer in the turn after",
                [
                    "IosRow": [.body: 6],
                    "PictureRows": [.body: 3],
                ]
            )
        ]
    )

    static let removePersonExceptions: [Exception] = exceptions(
        of: .people(.removePerson),
        [
            (
                "the question closes, the person's page empties as their read answers none, and empties its bar as the pop ends the read",
                [
                    "IosNavBar": [.body: 2],
                    "IosScreen": [.body: 2],
                    "IosSettingsPerson": [.body: 3],
                ]
            ),
            albumRowsArrival,
        ]
    )

    static let leavePageWhileRemovingExceptions: [Exception] =
        [
            Interaction.people(.leavePageWhileRemovingPicture),
            .people(.leavePageWhileRemovingADevice),
        ]
        .flatMap { exceptions(of: $0, [albumRowsArrival]) }

    static let confirmCutOffTooEarlyExceptions: [Exception] = exceptions(
        of: .people(.confirmCutOffTooEarly),
        [
            (
                "the step closes on the tap, and the message that asks to retry shows as core answers",
                [
                    "SessionAlertContainer": [.body: 2]
                ]
            )
        ]
    )

    static let confirmCutOffWhileSyncingExceptions: [Exception] = exceptions(
        of: .people(.confirmCutOffWhileSyncing),
        [
            (
                "the step closes on the tap, and the message that asks to retry shows as core answers",
                [
                    "SessionAlertContainer": [.body: 2]
                ]
            )
        ]
    )
}
