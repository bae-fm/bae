import BaeKitViews

/// Reset in the reset's warning, Retry after a failed reset and Finish reset
/// from cloud each show the resetting screen, then the library it opens.
extension WorkBudgets {
    private static let resetReason =
        "the window shows the resetting screen, then the opening screen, then lays out the library as its reads answer"

    private static let resetBodies:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the main window switches to resetting, then to opening and to the library",
                [
                    "MainWindowRoot": [.body: 3]
                ]
            ),
            (
                "the welcome window and its progress screen change from resetting to opening",
                [
                    "WelcomeListingsScope": [.body: 2],
                    "MacWelcomeWindow": [.body: 2],
                    "MacWelcomeOpeningContainer": [.body: 2],
                    "MacWelcomeOpening": [.body: 2],
                    "MacProgressContainer": [.body: 4],
                    "MacSpinner": [.body: 2],
                ]
            ),
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                [
                    "MacLibraryAlbums": [.body: 2]
                ]
            ),
        ]

    static let resetFromCloudTurns = TurnException(
        interaction: .welcomeRecovery(.reset),
        turns: 5,
        reason: resetReason
    )

    static let resetFromCloudExceptions = exceptions(
        of: .welcomeRecovery(.reset),
        resetBodies
    )

    static let retryResetFromCloudTurns = TurnException(
        interaction: .welcomeRecovery(.retryReset),
        turns: 5,
        reason: resetReason
    )

    static let retryResetFromCloudExceptions = exceptions(
        of: .welcomeRecovery(.retryReset),
        resetBodies
    )

    static let finishStoppedResetTurns = TurnException(
        interaction: .welcomeRecovery(.finishReset),
        turns: 5,
        reason: resetReason
    )

    static let finishStoppedResetExceptions = exceptions(
        of: .welcomeRecovery(.finishReset),
        resetBodies
    )
}
