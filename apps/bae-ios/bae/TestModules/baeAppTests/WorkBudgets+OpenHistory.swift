import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as History opens, by why.
    static let openHistoryExceptions: [Exception] = exceptions(
        of: .openHistory,
        [
            (
                "the screen and bar update when the count supplies the filter menu",
                [
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 3],
                ]
            ),
            (
                "each cover updates when its image decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "the library's screen under History runs again as the push changes the values in its environment",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
        ]
    )
}
