import BaeKitViews

extension WorkBudgets {
    static let createOverOpenOneTurns = TurnException(
        interaction: .libraryOpening(.createOverOpenOne),
        turns: 6,
        reason:
            "the step shows that it creates, the library opens, its shell takes the old one's place, the sheet goes and the albums' first read answers"
    )

    static let failedSwitchTurns = TurnException(
        interaction: .libraryOpening(.failedSwitch),
        turns: 3,
        reason:
            "the open library takes the loading screen's place, the title bar measures the Activity button the failure brings, and the search field moves"
    )

    static let libraryOpeningExceptions =
        exceptions(
            of: .libraryOpening(.showListFailureDetails),
            [
                (
                    "the Details button redraws for its pressed state and release",
                    [
                        "MacBorderlessButtonStyle.Face": [.body: 2]
                    ]
                )
            ]
        )
        + exceptions(
            of: .libraryOpening(.retryList),
            [
                (
                    "the welcome gives way to the loading screen, then comes back with the second failure",
                    [
                        "MacItem": [.body: 2],
                        "MacNotice": [.body: 2],
                        "MacWelcomeHome": [.body: 2],
                        "MacWelcomeWindow": [.body: 2],
                        "MainWindowRoot": [.body: 2],
                        "WelcomeListingsScope": [.body: 2],
                    ]
                ),
                (
                    "the welcome's buttons draw as it comes back, and again as its listing answers, and Retry for its pressed state",
                    [
                        "MacButton": [.body: 7]
                    ]
                ),
            ]
        )
        + exceptions(
            of: .libraryOpening(.createOverOpenOne),
            [
                (
                    "the name step turns its field and buttons off while the library is created",
                    [
                        "FieldColumn": [.body: 2],
                        "MacBorderlessButtonStyle.Face": [.body: 2],
                        "MacStep": [.body: 2],
                        "MacStepActions": [.body: 2],
                        "MacTextField": [.body: 2],
                        "MacWelcomeCreate": [.body: 2],
                    ]
                ),
                (
                    "the main window switches to opening and then to the new library",
                    [
                        "MainWindowChrome": [.body: 2],
                        "MainWindowRoot": [.body: 2],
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
        + exceptions(
            of: .libraryOpening(.retryStillLocked),
            [
                (
                    "the main window switches to opening and then to the locked screen",
                    [
                        "MacWelcomeWindow": [.body: 2],
                        "MainWindowRoot": [.body: 2],
                        "WelcomeListingsScope": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .libraryOpening(.lockedSwitch),
            [
                (
                    "the main window switches to opening and then to the locked screen",
                    [
                        "MainWindowChrome": [.body: 2],
                        "MainWindowRoot": [.body: 2],
                    ]
                )
            ]
        )
        + exceptions(
            of: .libraryOpening(.failedSwitch),
            [
                (
                    "the main window switches to opening and then back to the open library",
                    [
                        "MainWindowChrome": [.body: 2],
                        "MainWindowRoot": [.body: 2],
                    ]
                ),
                (
                    "the title bar pads for the Activity button that the failure brings, so that the search field keeps its width",
                    [
                        "MacTitleBar": [.body: 2]
                    ]
                ),
            ]
        )
}
