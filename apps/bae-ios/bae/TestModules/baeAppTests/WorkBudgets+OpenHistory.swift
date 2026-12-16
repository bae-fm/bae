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
                "the screen runs its body as it is made, when its store makes its list, and when the list's count carries the menu of whose plays; the screen and its bar run again with it",
                [
                    "IosHistory": [.body: 3],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 3],
                ]
            ),
            (
                "the plays run as the list answers its count and its rows",
                [
                    "HistoryPlays": [.body: 3],
                    "Artwork": [.body: 6],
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
