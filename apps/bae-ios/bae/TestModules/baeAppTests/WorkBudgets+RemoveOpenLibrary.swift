import BaeKitViews

/// The window lays out in more turns than the default as the open library's removal closes it and the welcome asks to remove it.
extension WorkBudgets {
    static let removeOpenLibraryTurns = TurnException(
        interaction: .removeOpenLibrary,
        turns: 10,
        reason:
            "the menu's closing, the library's close and the welcome's listing and question lay the window out in turns of their own"
    )

    /// Each view type over its default as the open library's removal runs, by why.
    static let removeOpenLibraryExceptions: [Exception] = exceptions(
        of: .removeOpenLibrary,
        [
            (
                "the session replaces the library's screen with the closing's steps and then the welcome, whose library list, saved codes and removal question each run the screens' rows, lists and menus again as their reads answer",
                [
                    "ContentView": [.body: 2],
                    "IosList": [.body: 3],
                    "IosMoreMenu": [.body: 5],
                    "IosRow": [.body: 8],
                    "IosScreen": [.body: 6],
                    "IosSection": [.body: 3],
                    "IosSwipeBack": [.body: 6],
                    "IosWelcomeHome": [.body: 3],
                    "LibraryRemovalAlerts": [.body: 5],
                    "LibraryRow": [.body: 6],
                    "Logo": [.body: 3],
                    "SavedCodesSection": [.body: 4],
                    "WelcomeHome": [.body: 4],
                ]
            )
        ]
    )
}
