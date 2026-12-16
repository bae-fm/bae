import BaeKitViews

extension WorkBudgets {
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
                    "LibraryListState": [.body: 2],
                    "PaginatedListContainer": [.body: 2],
                ]
            )
        ]
    )
}
