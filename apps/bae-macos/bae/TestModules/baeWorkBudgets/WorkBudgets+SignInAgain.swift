import BaeKitViews

/// Each Sign in again press replaces a failed reset's screen with the same
/// screens: resetting, which says that it signs in, opening, then the
/// library.
extension WorkBudgets {
    private static let signInAgainReason =
        "the window shows the resetting screen, then what it says while it signs in, then the opening screen, then lays out the library as its reads answer"

    private static let signInAgainBodies:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the main window switches to resetting, then to opening and to the library",
                [
                    "MainWindowRoot": [.body: 3]
                ]
            ),
            (
                "the welcome window and its progress screen change from resetting to signing in to opening",
                [
                    "WelcomeListingsScope": [.body: 2],
                    "MacWelcomeWindow": [.body: 2],
                    "MacWelcomeOpeningContainer": [.body: 3],
                    "MacWelcomeOpening": [.body: 3],
                    "MacProgressContainer": [.body: 7],
                    "MacSpinner": [.body: 3],
                ]
            ),
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                [
                    "MacLibraryAlbums": [.body: 2]
                ]
            ),
        ]

    static let signInAgainOnResetScreenTurns = TurnException(
        interaction: .welcome(.signInAgainOnResetScreen),
        turns: 6,
        reason: signInAgainReason
    )

    static let signInAgainOnResetScreenExceptions = exceptions(
        of: .welcome(.signInAgainOnResetScreen),
        signInAgainBodies
    )

    static let signInAgainOnWelcomeTurns = TurnException(
        interaction: .welcome(.signInAgainOnWelcome),
        turns: 6,
        reason: signInAgainReason
    )

    static let signInAgainOnWelcomeExceptions = exceptions(
        of: .welcome(.signInAgainOnWelcome),
        signInAgainBodies
    )

    static let signInAgainOnUnfinishedResetTurns = TurnException(
        interaction: .welcomeRecovery(.signInAgain),
        turns: 6,
        reason: signInAgainReason
    )

    static let signInAgainOnUnfinishedResetExceptions = exceptions(
        of: .welcomeRecovery(.signInAgain),
        signInAgainBodies
    )
}
