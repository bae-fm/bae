import BaeKitViews

/// The exceptions to the default budgets for `.openPlaylist`.
extension WorkBudgets {
    static let openPlaylistExceptions: [Exception] = exceptions(
        of: .openPlaylist,
        [
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "LiveReadContainer": [.body: 4]
                ]
            ),
            (
                "the page's bar and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosNavBar": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
        ]
    )
}
