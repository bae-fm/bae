import BaeKitViews

extension WorkBudgets {
    static let retryLockedWelcomeLibraryTurns = TurnException(
        interaction: .retryLockedWelcomeLibrary,
        turns: 5,
        reason:
            "the keychain screen gives way to opening and the window resizes and lays out the library when its first reads answer"
    )

    static let retryLockedWelcomeLibraryExceptions = exceptions(
        of: .retryLockedWelcomeLibrary,
        [
            (
                "the main window switches to opening and then to the library",
                [
                    "MainWindowRoot": [.body: 2]
                ]
            ),
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                [
                    "LibraryAlbumsContent": [.body: 2]
                ]
            ),
            (
                "the title bar updates its search",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 2],
                ]
            ),
            (
                "Try again redraws for its pressed state and release",
                [
                    "PrimaryButtonStyle.Face": [.body: 2]
                ]
            ),
        ]
    )
}
