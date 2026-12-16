import BaeKitViews

/// The window lays out in more turns than the default as History opens.
extension WorkBudgets {
    static let openHistoryTurns = TurnException(
        interaction: .openHistory,
        turns: 10,
        reason:
            "the push, the answers of the list's count and rows, and the covers' placeholders lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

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
