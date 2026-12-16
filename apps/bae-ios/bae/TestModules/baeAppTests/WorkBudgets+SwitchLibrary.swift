import BaeKitViews

/// The window lays out in more turns than the default as another library opens in place of the open one.
extension WorkBudgets {
    static let switchLibraryTurns = TurnException(
        interaction: .switchLibrary,
        turns: 7,
        reason:
            "the app's session shows the opening's steps, the closing's steps and then the new library's screen, each laid out in turns of its own, and the fake hands the answers on"
    )

    /// Each view type over its default as another library opens, by why.
    static let switchLibraryExceptions: [Exception] = exceptions(
        of: .switchLibrary,
        [
            (
                "the session replaces the open library's screen with the opening's steps, the closing's steps and the new library's screen, and each replacement runs the root view and the library screen again; the new library's grid and its list state run as their reads answer",
                [
                    "ContentView": [.body: 3],
                    "IosLibraryScreen": [.body: 12],
                    "IosLibraryScreenContainer": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosNowPlayingBarContainer": [.body: 11],
                    "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 4],
                    "LibrariesScreenContainer": [.body: 2],
                    "LibraryRemovalAlerts": [.body: 2],
                    "LibraryListState": [.body: 2],
                    "PaginatedListContainer": [.body: 2],
                ]
            )
        ]
    )
}
