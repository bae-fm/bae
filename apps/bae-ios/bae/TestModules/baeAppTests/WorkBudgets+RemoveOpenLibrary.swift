import BaeKitViews

extension WorkBudgets {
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
                    "IosScreen": [.body: 6],
                    "IosSection": [.body: 3],
                    "IosSwipeBack": [.body: 6],
                    "IosWelcomeHome": [.body: 3],
                    "Logo": [.body: 3],
                    "SavedCodesSection": [.body: 4],
                    "WelcomeHome": [.body: 4],
                ]
            ),
            (
                "the welcome's rows draw, dim with progress as the count of the library's unsent changes starts, and return when it ends",
                ["LibraryActionAvailability": [.body: 9]]
            ),
            (
                "the welcome's removal question draws empty and then shows the question when the count answers",
                ["LibraryRemovalAlerts": [.body: 4]]
            ),
        ]
    )
}
