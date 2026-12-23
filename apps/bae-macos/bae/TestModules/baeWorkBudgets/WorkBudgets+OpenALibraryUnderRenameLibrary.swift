import BaeKitViews

extension WorkBudgets {
    static let openALibraryUnderRenameLibraryTurns = TurnException(
        interaction: .openALibraryUnderRenameLibrary,
        turns: 4,
        reason:
            "The sheet closes, the window shows the loading screen, then the other library's shell, and then that library's empty notice."
    )

    static let openALibraryUnderRenameLibraryExceptions = exceptions(
        of: .openALibraryUnderRenameLibrary,
        [
            (
                "The window shows the loading screen, then the other library's shell.",
                [
                    "MainWindowChrome": [.body: 2],
                    "MainWindowRoot": [.body: 2],
                ]
            ),
            (
                "The other library's albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers.",
                ["MacLibraryAlbums": [.body: 2]]
            ),
            (
                "The name field ends editing as AppKit dismisses the sheet.",
                ["BoxedField": [.body: 2]]
            ),
        ]
    )
}
