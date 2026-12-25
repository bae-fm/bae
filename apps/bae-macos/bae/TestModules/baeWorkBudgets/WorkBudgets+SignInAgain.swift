import BaeKitViews

/// Both Sign in again presses replace a failed reset's notice with the same
/// screens: resetting, which says that it signs in, opening, then the
/// library.
extension WorkBudgets {
    private static let signInAgainReason =
        "the window shows the resetting screen, then what it says while it signs in, then the opening screen, then lays out the library as its reads answer"

    private static let signInAgainBodies:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the main window switches to resetting, gives that screen the reset's steps, then switches to opening and to the library",
                [
                    "MainWindowRoot": [.body: 4]
                ]
            ),
            (
                "the welcome window and its progress screen change from resetting to signing in to opening",
                [
                    "MacWelcomeWindow": [.body: 3],
                    "MacWelcomeOpeningContainer": [.body: 4],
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
        interaction: .signInAgainOnResetScreen,
        turns: 6,
        reason: signInAgainReason
    )

    static let signInAgainOnResetScreenExceptions = exceptions(
        of: .signInAgainOnResetScreen,
        signInAgainBodies
    )

    static let signInAgainOnWelcomeTurns = TurnException(
        interaction: .signInAgainOnWelcome,
        turns: 6,
        reason: signInAgainReason
    )

    static let signInAgainOnWelcomeExceptions = exceptions(
        of: .signInAgainOnWelcome,
        signInAgainBodies
    )

    /// Cancel on the welcome's sign-in brings the welcome's first screen back
    /// with the reset's notice.
    static let cancelSignInOnWelcomeExceptions = exceptions(
        of: .cancelSignInOnWelcome,
        [
            (
                "the welcome's first screen comes back with the listings the window keeps, then draws again as the listings it reads on each appearance answer",
                [
                    "LibraryRow": [.body: 2],
                    "MacButton": [.body: 8],
                    "MacIconButton": [.body: 2],
                    "MacItem": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 2],
                    "MacNotice": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacWelcomeHome": [.body: 3],
                    "MacWelcomeLibraryList": [.body: 2],
                ]
            )
        ]
    )
}
