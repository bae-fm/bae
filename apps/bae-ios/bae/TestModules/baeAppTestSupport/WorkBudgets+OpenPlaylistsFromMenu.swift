import BaeKitViews

/// The exceptions to the default budgets for `.openPlaylistsFromMenu`.
extension WorkBudgets {
    static let openPlaylistsFromMenuExceptions: [Exception] = exceptions(
        of: .openPlaylistsFromMenu,
        [
            (
                "each of the screen's three containers runs as it is made and again as the reads it opens answer",
                [
                    "LiveReadContainer": [.body: 8]
                ]
            ),
            (
                "the screen's bar and its swipe back run as the screen is made and again as the push settles",
                [
                    "IosNavBar": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
        ]
    )
}
