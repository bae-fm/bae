import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a failed reset runs again, by
    /// Retry or by signing in again, by why.
    static let resetAgainExceptions: [Exception] =
        [
            Interaction.retryReset, .signInAgainOnResetScreen,
            .signInAgainOnUnfinishedReset,
        ]
        .flatMap { interaction in
            exceptions(
                of: interaction,
                [
                    (
                        "the session replaces the failed reset's screen with the reset's steps, the opening's steps and the library's screen, and each replacement runs the root view again, and the opening's steps run the welcome's lists scope a second time; the library's grid and its list state run as their reads answer",
                        [
                            "ContentView": [.body: 3],
                            "LibraryListState": [.body: 2],
                            "PaginatedListContainer": [.body: 2],
                            "WelcomeListingsScope": [.body: 2],
                        ]
                    )
                ]
            )
        } + signInAgainExceptions

    /// A reset that signs in again draws one more status than a retried one:
    /// that it signs in.
    private static let signInAgainExceptions: [Exception] = [
        Interaction.signInAgainOnResetScreen, .signInAgainOnUnfinishedReset,
    ]
    .flatMap { interaction in
        exceptions(
            of: interaction,
            [
                (
                    "the resetting screen says that it signs in before it shows the reset's steps, which runs the views from the screen's container down to the status line once more",
                    [
                        "ResettingScreenContainer": [.body: 2],
                        "ResettingScreen": [.body: 2],
                        "IosScreen": [.body: 3],
                        "InProgressScreen": [.body: 3],
                        "BootstrapStatusLine": [.body: 2],
                    ]
                ),
                (
                    "the steps that the sign-in precedes, and after a stopped reset the open's steps too, which the same call goes on with",
                    [
                        "IosProgressContainer": [
                            .body: interaction == .signInAgainOnUnfinishedReset
                                ? 3 : 2
                        ]
                    ]
                ),
            ]
        )
    }
}
