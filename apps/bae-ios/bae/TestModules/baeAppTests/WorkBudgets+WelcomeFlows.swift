import BaeKitViews

/// The exceptions to the default budgets for the welcome's flows.
extension WorkBudgets {
    static let readInviteExceptions: [Exception] = exceptions(
        of: .readInvite,
        [
            (
                "the sheet and its field run as the typed code reads and again as the lookup for a join under way answers, which puts the name step in their place",
                [
                    "CodeEntryScreen": [.body: 2],
                    "IosSheet": [.body: 2],
                    "IosTextField": [.body: 4],
                ]
            )
        ]
    )

    static let joinLibraryExceptions: [Exception] = exceptions(
        of: .joinLibrary,
        [
            (
                "the flow runs its step as the join starts and again as its states arrive",
                [
                    "CodeEntryScreen": [.body: 3],
                    "IosScreen": [.body: 3],
                    "IosStep": [.body: 3],
                    "JoinWaitingStep": [.body: 3],
                    "BootstrapStatusLine": [.body: 2],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let acknowledgeEndedInviteExceptions: [Exception] = exceptions(
        of: .acknowledgeEndedInvite,
        [
            (
                "the first screen is made again and runs once more as its two lists answer",
                [
                    "IosScreen": [.body: 2],
                    "LibraryRemovalAlerts": [.body: 2],
                    "SavedCodesSection": [.body: 2],
                    "WelcomeHome": [.body: 2],
                ]
            )
        ]
    )

    static let readPairingCodeExceptions: [Exception] = exceptions(
        of: .readPairingCode,
        [
            (
                "the flow takes the screen as the pairing starts, then draws the code to check as its state arrives",
                [
                    "CodeEntryScreen": [.body: 3],
                    "IosScreen": [.body: 3],
                    "IosTextField": [.body: 2],
                    "PairingWaitingStep": [.body: 3],
                    "BootstrapStatusLine": [.body: 2],
                    "CodeRunningStep": [.body: 2],
                    "InProgressScreen": [.body: 2],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let readRestoreCodeWithoutKeyExceptions: [Exception] = exceptions(
        of: .readRestoreCodeWithoutKey,
        [
            (
                "the code sheet gives way to the S3 key sheet, whose second field takes the focus after it is made",
                [
                    "IosSheet": [.body: 3],
                    "IosTextField": [.body: 4],
                ]
            )
        ]
    )

    static let addS3KeyExceptions: [Exception] = exceptions(
        of: .addS3Key,
        [
            (
                "the running step takes the sheet's place, and draws its line as it is made and again as the line takes its steps",
                [
                    "CodeEntryScreen": [.body: 2],
                    "IosScreen": [.body: 2],
                    "BootstrapStatusLine": [.body: 2],
                    "CodeRunningStep": [.body: 2],
                    "InProgressScreen": [.body: 2],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let restoreFromCodeExceptions: [Exception] = exceptions(
        of: .restoreFromCode,
        [
            (
                "the running step takes the sheet's place as the restore starts, and draws its line again as the connecting state arrives",
                [
                    "CodeEntryScreen": [.body: 3],
                    "IosScreen": [.body: 3],
                    "IosTextField": [.body: 2],
                    "BootstrapStatusLine": [.body: 2],
                    "CodeRunningStep": [.body: 3],
                    "InProgressScreen": [.body: 3],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let restoreSavedCodeExceptions: [Exception] = exceptions(
        of: .restoreSavedCode,
        [
            (
                "the running step takes the screen over the welcome as the restore starts",
                [
                    "CodeEntryScreen": [.body: 3],
                    "IosScreen": [.body: 3],
                    "BootstrapStatusLine": [.body: 2],
                    "CodeRunningStep": [.body: 2],
                    "InProgressScreen": [.body: 2],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let deleteSavedCodeExceptions: [Exception] = exceptions(
        of: .deleteSavedCode,
        [
            (
                "the rows dim while the code is deleted and the list is read again",
                [
                    "LibraryActionAvailability": [.body: 2],
                    "SavedCodesSection": [.body: 4],
                ]
            )
        ]
    )

    static let openWelcomeLibraryDetailsExceptions: [Exception] = exceptions(
        of: .openWelcomeLibraryDetails,
        [
            (
                "the four rows run as the sheet is made, and one runs again as the standing arrives",
                [
                    "LibraryStandingRows": [.body: 5]
                ]
            )
        ]
    )

    static let askToRemoveWelcomeLibraryExceptions: [Exception] = exceptions(
        of: .askToRemoveWelcomeLibrary,
        [
            (
                "the rows dim while the unsent changes are counted and return as the question shows",
                [
                    "LibraryActionAvailability": [.body: 4]
                ]
            )
        ]
    )

    static let removeWelcomeLibraryExceptions: [Exception] = exceptions(
        of: .removeWelcomeLibrary,
        [
            (
                "the rows dim while the library is removed and return once it has left the list; the alerts take the question down, and run again as the welcome makes them with new closures",
                [
                    "LibraryActionAvailability": [.body: 4],
                    "LibraryRemovalAlerts": [.body: 2],
                ]
            )
        ]
    )
}
