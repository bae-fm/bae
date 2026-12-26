import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as another library opens, by why.
    static let switchLibraryExceptions: [Exception] = exceptions(
        of: .switchLibrary,
        [
            (
                "the session replaces the open library's screen with the opening's steps, the closing's steps and the new library's screen, and each replacement runs the root view again, and the closing's steps run the welcome's lists scope a second time; the new library's grid and its list state run as their reads answer",
                [
                    "ContentView": [.body: 3],
                    "LibraryListState": [.body: 2],
                    "PaginatedListContainer": [.body: 2],
                    "WelcomeListingsScope": [.body: 2],
                ]
            )
        ]
    )
}
