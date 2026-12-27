import BaeKitViews

extension WorkBudgets {
    static let switchToListedLibraryTurns = TurnException(
        interaction: .mainWindow(.switchToListedLibrary),
        turns: 5,
        reason:
            "The window shows the loading screen, then the other library's shell, and then that library's albums as their reads answer."
    )

    static let switchToListedLibraryExceptions = exceptions(
        of: .mainWindow(.switchToListedLibrary),
        [
            (
                "The window shows the loading screen, then the other library's shell.",
                [
                    "MainWindowChrome": [.body: 2],
                    "MainWindowRoot": [.body: 2],
                ]
            ),
            (
                "The other library's albums view shows nothing while the album list's first read runs, then its grid when it answers.",
                ["MacLibraryAlbums": [.body: 2]]
            ),
        ]
    )
}
