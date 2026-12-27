import BaeKitViews

extension WorkBudgets {
    static let retryBusyWelcomeLibraryTurns = TurnException(
        interaction: .welcome(.retryBusyWelcomeLibrary),
        turns: 5,
        reason:
            "the failed-open notice gives way to opening and the window resizes and lays out the library when its first reads answer"
    )

    static let retryBusyWelcomeLibraryExceptions = exceptions(
        of: .welcome(.retryBusyWelcomeLibrary),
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
                    "MacLibraryAlbums": [.body: 2]
                ]
            ),
        ]
    )
}
