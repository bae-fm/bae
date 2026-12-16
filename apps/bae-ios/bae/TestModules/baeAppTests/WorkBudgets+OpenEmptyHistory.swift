import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as History opens with no plays, by why.
    static let openEmptyHistoryExceptions: [Exception] = exceptions(
        of: .openEmptyHistory,
        [
            (
                "the screen and bar update when the count supplies the filter menu",
                [
                    "IosNavBar": [.body: 2]
                ]
            ),
            (
                "the library's screen under History runs again as the push changes the values in its environment",
                [
                    "IosLibraryScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
            (
                "the first history answer fills the menu and supplies the empty state",
                [
                    "HistoryContents": [.body: 2],
                    "HistoryFilter": [.body: 2],
                ]
            ),
        ]
    )
}
