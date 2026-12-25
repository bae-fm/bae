import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the open library's removal runs, by why.
    static let removeOpenLibraryExceptions: [Exception] = exceptions(
        of: .removeOpenLibrary,
        [
            (
                "the session replaces the library's screen with the closing's steps and then the welcome, whose library list, saved codes and removal question run the welcome and its screen again as their reads answer",
                [
                    "ContentView": [.body: 2],
                    "IosScreen": [.body: 4],
                    "SavedCodesSection": [.body: 2],
                    "IosWelcomeLibraries": [.body: 2],
                    "WelcomeListingsScope": [.body: 2],
                ]
            ),
            (
                "the welcome's rows draw, dim with progress as the count of the library's unsent changes starts, and return when it ends",
                ["LibraryActionAvailability": [.body: 9]]
            ),
            (
                "the welcome's removal question draws empty and then shows the question when the count answers",
                ["IosWelcomeRemove": [.body: 3]]
            ),
        ]
    )
}
