import BaeKitViews

extension WorkBudgets {
    static let retryBusyWelcomeLibraryTurns = TurnException(
        interaction: .retryBusyWelcomeLibrary,
        turns: 5,
        reason:
            "the failed-open notice gives way to opening and the window resizes and lays out the library when its first reads answer"
    )

    static let retryBusyWelcomeLibraryExceptions = exceptions(
        of: .retryBusyWelcomeLibrary,
        [
            (
                "the main window switches to opening and then to the library",
                [
                    "MainWindowRoot": [.body: 2]
                ]
            ),
            (
                "the library's pending grid becomes an empty grid and the title bar updates its search",
                [
                    "LibraryView": [.body: 2],
                    "MacActivityButton": [.body: 2],
                    "MacAvatarButton": [.body: 2],
                    "MacSearchField": [.body: 2],
                    "MacSectionTabs": [.body: 2],
                    "MacTitleBar": [.body: 2],
                    "PageBackground": [.body: 2],
                ]
            ),
            (
                "the failed-open notice's secondary button redraws for the Retry press and release",
                [
                    "SecondaryButtonStyle.Face": [.body: 4]
                ]
            ),
        ]
    )
}
