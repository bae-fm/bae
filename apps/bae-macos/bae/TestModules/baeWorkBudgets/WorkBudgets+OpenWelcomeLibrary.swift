import BaeKitViews

extension WorkBudgets {
    static let openWelcomeLibraryTurns = TurnException(
        interaction: .openWelcomeLibrary,
        turns: 5,
        reason:
            "the window shows opening, resizes to the library's size, then lays out the grid and title bar as the first reads answer"
    )

    static let openWelcomeLibraryExceptions = exceptions(
        of: .openWelcomeLibrary,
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
        ]
    )
}
