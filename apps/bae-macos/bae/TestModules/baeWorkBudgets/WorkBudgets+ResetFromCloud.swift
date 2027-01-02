import BaeKitViews

/// Reset in the reset's warning, Retry after a failed reset and Finish reset
/// from cloud each show the resetting screen, then the library it opens.
extension WorkBudgets {
    private static let resetReason =
        "the window shows the resetting screen, then the opening screen, then lays out the library as its reads answer"

    private static let emptyAlbums:
        (reason: String, views: [String: [ViewWork: Int]]) =
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                [
                    "MacLibraryAlbums": [.body: 2]
                ]
            )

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
            emptyAlbums,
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
        reason:
            "the window shows the opening screen, then the resetting screen as core finishes the reset, then the opening screen again, then lays out the library as its reads answer"
    )

    static let finishStoppedResetExceptions = exceptions(
        of: .welcomeRecovery(.finishReset),
        [
            (
                "the main window switches to opening, then to resetting, back to opening and to the library",
                [
                    "MainWindowRoot": [.body: 4]
                ]
            ),
            (
                "the welcome window and its progress screen change from opening to resetting and back",
                [
                    "WelcomeListingsScope": [.body: 3],
                    "MacWelcomeWindow": [.body: 3],
                    "MacWelcomeOpeningContainer": [.body: 3],
                    "MacWelcomeOpening": [.body: 3],
                    "MacProgressContainer": [.body: 6],
                    "MacSpinner": [.body: 3],
                ]
            ),
            emptyAlbums,
        ]
    )
}
