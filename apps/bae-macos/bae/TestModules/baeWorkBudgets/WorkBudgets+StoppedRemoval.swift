import BaeKitViews

/// Retry on a failed removal and Finish removing run a removal from the
/// welcome's list, which ends with no library left. Retry on a removal that
/// left files deletes them.
extension WorkBudgets {
    private static let removalReason =
        "the row shows the removal running, then the list gives way to the first-run actions as the listing answers"

    private static let removalBodies:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the chooser turns off the row and Add library while the removal runs, then reads its list again",
            [
                "LibraryRow": [.body: 2],
                "MacButton": [.body: 6],
                "MacMenuOpener": [.body: 3],
                "MacSheetFooter": [.body: 2],
                "MacWelcomeHome": [.body: 3],
                "MacWelcomeLibraryList": [.body: 2],
            ]
        )

    static let retryWelcomeRemovalTurns = TurnException(
        interaction: .welcomeRecovery(.retryRemoval),
        turns: 3,
        reason: removalReason
    )

    static let retryWelcomeRemovalExceptions = exceptions(
        of: .welcomeRecovery(.retryRemoval),
        [removalBodies]
    )

    static let finishWelcomeRemovalTurns = TurnException(
        interaction: .welcomeRecovery(.finishRemoval),
        turns: 3,
        reason: removalReason
    )

    static let finishWelcomeRemovalExceptions = exceptions(
        of: .welcomeRecovery(.finishRemoval),
        [
            removalBodies,
            (
                "the row's line gives way to the removal's steps, beside the ring's",
                [
                    "MacProgressContainer": [.body: 6]
                ]
            ),
        ]
    )

    static let finishLeftFilesTurns = TurnException(
        interaction: .welcomeRecovery(.finishLeftFiles),
        turns: 3,
        reason:
            "Retry goes off, the finishing's step shows, then the notice leaves"
    )

    static let finishLeftFilesExceptions = exceptions(
        of: .welcomeRecovery(.finishLeftFiles),
        [
            (
                "the welcome turns its actions off while the files are deleted, then on again",
                [
                    "MacWelcomeActions": [.body: 2],
                    "MacWelcomeHome": [.body: 2],
                ]
            ),
            (
                "the finishing's step takes its place under the notice",
                [
                    "MacProgressContainer": [.body: 2]
                ]
            ),
        ]
    )
}
