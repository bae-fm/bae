import BaeKitViews

extension WorkBudgets {
    static let createWelcomeLibraryTurns = TurnException(
        interaction: .createWelcomeLibrary,
        turns: 6,
        reason:
            "the name step shows the running create, then the window shows the opening screen and lays out the library as its reads answer"
    )

    static let createWelcomeLibraryExceptions = exceptions(
        of: .createWelcomeLibrary,
        [
            (
                "the name step changes its field and buttons to their running state while core creates the library",
                [
                    "MacWelcomeCreate": [.body: 2],
                    "FieldColumn": [.body: 2],
                    "MacStep": [.body: 2],
                    "MacStepActions": [.body: 2],
                    "MacTextField": [.body: 2],
                    "MacBorderlessButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "the create button redraws for the press, release, and the disabled state while creation runs",
                [
                    "PrimaryButtonStyle.Face": [.body: 4]
                ]
            ),
            (
                "the main window replaces the welcome with opening, then with the new library",
                [
                    "MainWindowRoot": [.body: 2]
                ]
            ),
            (
                "the newly opened library first shows its chrome and then lays out the title-bar controls as the fake's first reads answer",
                [
                    "MacTitleBar": [.body: 2]
                ]
            ),
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                [
                    "MacLibraryAlbums": [.body: 2]
                ]
            ),
        ]
    )
}
