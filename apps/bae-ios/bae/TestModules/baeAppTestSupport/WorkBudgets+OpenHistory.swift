import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as History opens, by why.
    static let openHistoryExceptions: [Exception] = exceptions(
        of: .history(.open),
        [
            (
                "the screen and bar update when the count supplies the filter menu",
                [
                    "IosNavBar": [.body: 2]
                ]
            ),
            (
                "the swipe back runs again as the push changes the values in its environment",
                [
                    "IosSwipeBack": [.body: 2]
                ]
            ),
            (
                "the first history answer fills the menu and the list",
                [
                    "HistoryContents": [.body: 2],
                    "HistoryFilter": [.body: 2],
                ]
            ),
        ]
    )
}
