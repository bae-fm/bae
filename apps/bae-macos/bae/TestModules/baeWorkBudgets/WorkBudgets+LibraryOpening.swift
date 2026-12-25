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
                    "the failure's Activity button widens the title bar's trailing part, which moves the search field, and the window, which places the search card by the field, draws its title bar, its content and its playback bar again",
                    [
                        "MacIconButton": [.body: 8],
                        "MacMainWindow": [.body: 2],
                        "MacMainWindowContainer": [.body: 2],
                        "MacNowPlayingBar": [.body: 2],
                        "MacNowPlayingBarContainer": [.body: 2],
                        "MacPlayPause": [.body: 2],
                        "MacSearchCardContainer": [.body: 2],
                        "MacShuffleButton": [.body: 2],
                        "MacTitleBar": [.body: 4],
                        "MacTransport": [.body: 2],
                        "MacVolumeSlider": [.body: 2],
                        "ModalHosted": [.body: 8],
                        "NowPlayingQueueButtonContainer": [.body: 2],
                        "PlayPauseControl": [.body: 2],
                        "PlaybackFailureAlert": [.body: 2],
                        "PlaybackProgressView": [.body: 2],
                    ]
                ),
            ]
        )
}
