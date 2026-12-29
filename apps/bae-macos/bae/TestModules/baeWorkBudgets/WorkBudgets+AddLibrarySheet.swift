import BaeKitViews

extension WorkBudgets {
    static let openCodeEntryOverLibraryTurns = TurnException(
        interaction: .addLibrary(.openCodeEntryOverLibrary),
        turns: 3,
        reason:
            "the Add library sheet and the code sheet over it lay out, the libraries' read lists the open library on the first screen under the code sheet, then the Add library sheet grows to fit the list"
    )

    static let openCodeEntryFromMenuExceptions = exceptions(
        of: .addLibrary(.openCodeEntryFromMenu),
        [codeFieldFocus]
    )

    /// The first screen as it shows for the first time with the Enter code
    /// sheet over it.
    private static let codeSheetFirstScreen:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the first screen, under the code sheet, draws before its lists are read, again as the libraries' read answers and again as the saved codes' read answers",
            [
                "MacWelcomeHome": [.body: 3],
                "MacWelcomeLibraryList": [.body: 2],
                "LibraryRow": [.body: 2],
                "MacMoreMenu": [.body: 2],
                "MacIconButton": [.body: 2],
                "MacMenuOpener": [.body: 4],
                "MacButton": [.body: 6],
                "MacSheetFooter": [.body: 3],
            ]
        )

    static let openCodeEntryWithWindowClosedExceptions = exceptions(
        of: .addLibrary(.openCodeEntryWithWindowClosed),
        [codeFieldFocus, codeSheetFirstScreen]
    )

    static let openCodeEntryOverLibraryExceptions = exceptions(
        of: .addLibrary(.openCodeEntryOverLibrary),
        [
            codeFieldFocus,
            codeSheetFirstScreen,
        ]
    )

    static let createLibraryFromSheetTurns = TurnException(
        interaction: .addLibrary(.createFromSheet),
        turns: 6,
        reason:
            "the name step shows the running create, then the window shows the opening screen and lays out the library as its reads answer"
    )

    static let createLibraryFromSheetExceptions = exceptions(
        of: .addLibrary(.createFromSheet),
        [
            (
                "the name step changes its field and buttons to their running state while core creates the library",
                [
                    "MacWelcomeCreate": [.body: 2],
                    "FieldColumn": [.body: 2],
                    "MacStep": [.body: 2],
                    "MacStepActions": [.body: 2],
                    "MacTextField": [.body: 2],
                    "MacBorderlessButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "the window shows the opening screen in place of the open library's, then the new library's",
                [
                    "MainWindowChrome": [.body: 2],
                    "MainWindowRoot": [.body: 2],
                ]
            ),
            (
                "the albums view shows nothing while the album list's first read runs, then the empty library's notice when it answers",
                ["MacLibraryAlbums": [.body: 2]]
            ),
        ]
    )
}
