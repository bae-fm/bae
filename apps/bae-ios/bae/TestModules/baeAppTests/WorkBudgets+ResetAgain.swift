import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a failed reset runs again, by
    /// Retry or by signing in again, by why.
    static let resetAgainExceptions: [Exception] = [
        Interaction.retryReset, .signInAgainOnResetScreen,
        .signInAgainOnUnfinishedReset,
    ]
    .flatMap { interaction in
        exceptions(
            of: interaction,
            [
                (
                    "the session replaces the failed reset's screen with the reset's steps, the opening's steps and the library's screen, and each replacement runs the root view again; the library's grid and its list state run as their reads answer",
                    [
                        "ContentView": [.body: 3],
                        "LibraryListState": [.body: 2],
                        "PaginatedListContainer": [.body: 2],
                    ]
                )
            ]
        )
    }
}
