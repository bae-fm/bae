import BaeKitViews

/// The exceptions to the default budgets for the welcome's flows.
extension WorkBudgets {
    static let readInviteExceptions: [Exception] = exceptions(
        of: .readInvite,
        [
            (
                "The sheet updates as bae reads the invite and checks for a pending join. The answer opens the name step.",
                [
                    "IosWelcomeAddCode": [.body: 2],
                    "IosSheet": [.body: 2],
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
                    "IosScreen": [.body: 3],
                    "IosStep": [.body: 3],
                    "IosWelcomeAddCodeRunning": [.body: 3],
                    "IosWelcomeJoinWaiting": [.body: 3],
                    "BootstrapStatusLine": [.body: 2],
                    "IosProgressContainer": [.body: 4],
                    "RunningLines": [.body: 2],
                ]
            )
        ]
    )

    static let joinLeavingNoJoinUnderWayExceptions: [Exception] = exceptions(
        of: .joinLeavingNoJoinUnderWay,
        [
            (
                "the flow takes the waiting step, which runs as the join starts, as bae begins to follow it, as it ends and as the error arrives, then goes back to the name step with the error",
                [
                    "IosScreen": [.body: 5],
                    "IosStep": [.body: 5],
                    "IosWelcomeAddCode": [.body: 2],
                    "IosWelcomeAddCodeRunning": [.body: 4],
                    "IosWelcomeJoinWaiting": [.body: 4],
                    "BootstrapStatusLine": [.body: 3],
                    "IosProgressContainer": [.body: 6],
                    "RunningLines": [.body: 3],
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
                    "IosScreen": [.body: 3],
                    "IosWelcomeAddCodeRunning": [.body: 3],
                    "IosWelcomeAddThisDeviceWaiting": [.body: 3],
                    "BootstrapStatusLine": [.body: 2],
                    "IosWelcomeAddCodeAdding": [.body: 2],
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
                "The code sheet updates as bae reads the code and again as the S3 key sheet replaces it.",
                [
                    "IosSheet": [.body: 3]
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
                    "IosScreen": [.body: 2],
                    "BootstrapStatusLine": [.body: 2],
                    "IosWelcomeAddCodeRunning": [.body: 2],
                    "IosWelcomeAddCodeAdding": [.body: 2],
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
                runningRestoreBodies
            )
        ]
    )

    /// The bodies of a restore's running step, from its start until Cancel
    /// shows.
    static let runningRestoreBodies: [String: [ViewWork: Int]] = [
        "IosScreen": [.body: 3],
        "BootstrapStatusLine": [.body: 2],
        "IosWelcomeAddCodeRunning": [.body: 3],
        "IosWelcomeAddCodeAdding": [.body: 3],
        "InProgressScreen": [.body: 3],
        "IosProgressContainer": [.body: 4],
        "RunningLines": [.body: 2],
    ]

    static let restoreSavedCodeExceptions: [Exception] = exceptions(
        of: .restoreSavedCode,
        [
            (
                "the running step takes the screen over the welcome as the restore starts",
                [
                    "IosWelcomeAddCode": [.body: 2],
                    "IosScreen": [.body: 3],
                    "IosWelcomeAddCodeRunning": [.body: 2],
                    "BootstrapStatusLine": [.body: 2],
                    "IosWelcomeAddCodeAdding": [.body: 2],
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
        of: .welcomeLibrary(.openDetails),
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
        of: .welcomeLibrary(.askToRemove),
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
        of: .welcomeLibrary(.remove),
        [
            (
                "the rows dim while the library is removed and return once it has left the list",
                [
                    "LibraryActionAvailability": [.body: 4]
                ]
            )
        ]
    )
}
