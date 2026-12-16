import BaeKitViews

/// The window lays out in more turns than the default as History opens with no plays.
extension WorkBudgets {
    static let openEmptyHistoryTurns = TurnException(
        interaction: .openEmptyHistory,
        turns: 9,
        reason:
            "the push and the answers of the list's count and rows lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as History opens with no plays, by why.
    static let openEmptyHistoryExceptions: [Exception] = exceptions(
        of: .openEmptyHistory,
        [
            (
                "the screen runs its body as it is made, when its store makes its list, and when the list's count carries the menu of whose plays; the screen and its bar run again with it",
                [
                    "IosHistory": [.body: 3],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 3],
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
