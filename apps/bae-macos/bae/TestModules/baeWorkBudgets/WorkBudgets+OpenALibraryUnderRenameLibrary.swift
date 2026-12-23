import BaeKitViews

extension WorkBudgets {
    static let openALibraryUnderRenameLibraryTurns = TurnException(
        interaction: .openALibraryUnderRenameLibrary,
        turns: 4,
        reason:
            "The sheet closes, the window shows the loading screen, then the other library's shell, whose grid places its cards."
    )

    static let openALibraryUnderRenameLibraryExceptions = exceptions(
        of: .openALibraryUnderRenameLibrary,
        [
            (
                "As the loading screen replaces the open library's shell, the window builds that shell's title bar and grid again. The other library's shell then builds its own, whose grid draws again as its rows arrive.",
                [
                    "MacLibraryAlbums": [.body: 3],
                    "MacTitleBar": [.body: 3],
                    "MainWindowChrome": [.body: 2],
                    "MainWindowRoot": [.body: 2],
                ]
            ),
            (
                "The name field ends editing as AppKit dismisses the sheet.",
                ["BoxedField": [.body: 2]]
            ),
        ]
    )
}
