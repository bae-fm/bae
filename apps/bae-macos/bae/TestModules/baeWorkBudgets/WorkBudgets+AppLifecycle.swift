import BaeKitViews
import WorkBudgetTable

/// The budgets of `AppLifecycleInteraction`, whose interactions close, replace
/// or reset the open library under the app's windows.
extension WorkBudgets {
    static let appLifecycleQuestionTotals: [Interaction: Int] = [
        .appLifecycle(.resetBehindCopy): 767,
        .appLifecycle(.cancelCopyResetWait): 0,
        .appLifecycle(.failResetBehindCopy): 312,
        .appLifecycle(.retryResetBehindCopy): 713,
        .appLifecycle(.quit): 240,
        .appLifecycle(.quitWithFailingClose): 240,
        .appLifecycle(.closeStorageManager): 5,
        .appLifecycle(.showOpenStorageManager): 0,
        .appLifecycle(.closeLibraryBesideSideWindows): 395,
        .appLifecycle(.switchLibraryBesideSideWindows): 1557,
        .appLifecycle(.failWriteDuringClose): 295,
    ]

    static let appLifecycleTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .appLifecycle(.resetBehindCopy),
            turns: 6,
            reason:
                "The window shows the closing, resetting and opening screens, then lays out the library as its reads answer."
        ),
        TurnException(
            interaction: .appLifecycle(.failResetBehindCopy),
            turns: 4,
            reason:
                "The window shows the closing and resetting screens, then the welcome screen with the failure, and lays that out again as its listings arrive."
        ),
        TurnException(
            interaction: .appLifecycle(.retryResetBehindCopy),
            turns: 5,
            reason:
                "The window shows the resetting and opening screens, then lays out the library as its reads answer."
        ),
        TurnException(
            interaction: .appLifecycle(.quit),
            turns: 4,
            reason: quitTurnsReason
        ),
        TurnException(
            interaction: .appLifecycle(.quitWithFailingClose),
            turns: 4,
            reason: quitTurnsReason
        ),
        TurnException(
            interaction: .appLifecycle(.closeLibraryBesideSideWindows),
            turns: 4,
            reason:
                "The side windows say that no library is open as the close starts, and the primary window then shows the welcome chooser and fits its size."
        ),
        TurnException(
            interaction: .appLifecycle(.switchLibraryBesideSideWindows),
            turns: 6,
            reason:
                "The primary window shows the opening screen and then the other library, and each side window builds its content for that library and lays it out as its reads answer."
        ),
        TurnException(
            interaction: .appLifecycle(.failWriteDuringClose),
            turns: 4,
            reason:
                "Settings says that no library is open, the primary window shows the welcome chooser, and Settings presents the alert."
        ),
    ]

    private static let quitTurnsReason =
        "The window shows the welcome chooser once the close ends, fits its size and lays it out again as its listings arrive."

    static let appLifecycleExceptions: [Exception] =
        [
            exceptions(of: .appLifecycle(.resetBehindCopy), resetBodies),
            exceptions(
                of: .appLifecycle(.failResetBehindCopy),
                failedResetBodies
            ),
            exceptions(
                of: .appLifecycle(.retryResetBehindCopy),
                retryResetBodies
            ),
            exceptions(of: .appLifecycle(.quit), quitBodies),
            exceptions(of: .appLifecycle(.quitWithFailingClose), quitBodies),
            exceptions(
                of: .appLifecycle(.closeLibraryBesideSideWindows),
                closeBesideSideWindowsBodies
            ),
            exceptions(
                of: .appLifecycle(.switchLibraryBesideSideWindows),
                switchBesideSideWindowsBodies
            ),
            exceptions(
                of: .appLifecycle(.failWriteDuringClose),
                failedWriteDuringCloseBodies
            ),
        ]
        .flatMap { $0 }

    private typealias Bodies = [(
        reason: String, views: [String: [ViewWork: Int]]
    )]

    private static let openingAfterResetBodies: Bodies = [
        (
            "the welcome window and its progress screen change from one step of the reset to the next, then to opening",
            [
                "WelcomeListingsScope": [.body: 2],
                "MacWelcomeWindow": [.body: 2],
            ]
        ),
        (
            "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
            ["MacLibraryAlbums": [.body: 2]]
        ),
    ]

    private static let resetBodies: Bodies =
        openingAfterResetBodies + [
            (
                "the main window switches to closing, to resetting, to opening and to the library",
                ["MainWindowRoot": [.body: 4]]
            ),
            (
                "the progress screen shows the close's steps, then the reset's, then the open's",
                [
                    "MacWelcomeOpening": [.body: 3],
                    "MacWelcomeOpeningContainer": [.body: 3],
                    "MacProgressContainer": [.body: 6],
                    "MacSpinner": [.body: 3],
                ]
            ),
            (
                "the alert takes the notice once the library is open",
                ["ErrorAlert": [.body: 2]]
            ),
        ]

    private static let retryResetBodies: Bodies =
        openingAfterResetBodies + [
            (
                "the main window switches to resetting, to opening and to the library",
                ["MainWindowRoot": [.body: 3]]
            ),
            (
                "the progress screen shows the reset's steps, then the open's",
                [
                    "MacWelcomeOpening": [.body: 2],
                    "MacWelcomeOpeningContainer": [.body: 2],
                    "MacProgressContainer": [.body: 4],
                    "MacSpinner": [.body: 2],
                ]
            ),
        ]

    private static let failedResetBodies: Bodies = [
        (
            "the main window switches to closing, to resetting and to the welcome screen",
            [
                "MainWindowRoot": [.body: 3],
                "WelcomeListingsScope": [.body: 2],
                "MacWelcomeWindow": [.body: 2],
            ]
        ),
        (
            "the welcome screen shows the failure, then the listed library under it once the listing arrives, giving the failure's notice its Retry anew",
            [
                "MacWelcomeHome": [.body: 2],
                "MacNotice": [.body: 2],
                "MacItem": [.body: 2],
                "MacButton": [.body: 6],
            ]
        ),
    ]

    private static let welcomeAfterCloseBodies: Bodies = [
        (
            "the main window reads the session as the close starts and as it ends, when it switches to the welcome chooser",
            ["MainWindowRoot": [.body: 2]]
        ),
        (
            "the chooser shows the listed libraries once the listing arrives",
            ["MacWelcomeHome": [.body: 2]]
        ),
    ]

    private static let settingsAfterCloseBodies: Bodies = [
        (
            "Settings says that no library is open as the close starts, and gives its alert the store that replaces the library's as the close ends",
            ["SettingsWindowRoot": [.body: 2]]
        )
    ]

    private static let quitBodies: Bodies =
        welcomeAfterCloseBodies + settingsAfterCloseBodies + [
            (
                "the alerts of the two windows take the store that replaces the closed library's",
                [
                    "ErrorAlert": [.body: 3],
                    "CutOffQuestionAlert": [.body: 3],
                ]
            )
        ]

    private static let closeBesideSideWindowsBodies: Bodies =
        welcomeAfterCloseBodies + settingsAfterCloseBodies + [
            (
                "the Storage Manager says that no library is open as the close starts, and gives its alert the store that replaces the library's as the close ends",
                ["StorageManagerWindowRoot": [.body: 2]]
            ),
            (
                "the toolbar's filter field takes the off window's empty text and dims",
                ["StorageFilterField": [.body: 2]]
            ),
            (
                "the alerts of the three windows take the store that replaces the closed library's",
                [
                    "ErrorAlert": [.body: 4],
                    "CutOffQuestionAlert": [.body: 4],
                ]
            ),
        ]

    private static let switchBesideSideWindowsBodies: Bodies = [
        (
            "the primary window switches to the opening screen and then to the other library",
            [
                "MainWindowRoot": [.body: 2],
                "MainWindowChrome": [.body: 2],
            ]
        ),
        (
            "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
            ["MacLibraryAlbums": [.body: 2]]
        ),
        (
            "Settings builds the Appearance page for the other library, which draws its choices again as that library's settings arrive",
            [
                "MacAccentPicker": [.body: 2],
                "MacPictureChoice": [.body: 2],
            ]
        ),
        (
            "the Storage Manager builds its content for the other library, whose list, count and selection arrive one after another",
            [
                "MacStorageWindow": [.body: 2],
                "StorageReleaseList": [.body: 3],
                "MacSegmentedControl": [.body: 2],
                "MacIconButton": [.body: 6],
            ]
        ),
    ]

    private static let failedWriteDuringCloseBodies: Bodies =
        welcomeAfterCloseBodies + settingsAfterCloseBodies + [
            (
                "the alerts of the two windows take the store that replaces the closed library's, and Settings' alert then shows the failure and closes",
                [
                    "ErrorAlert": [.body: 5],
                    "CutOffQuestionAlert": [.body: 3],
                ]
            )
        ]
}
