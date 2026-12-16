import BaeKitViews

/// The exceptions to the default budgets for `.makePlaylist`.
extension WorkBudgets {
    static let makePlaylistExceptions: [Exception] = exceptions(
        of: .makePlaylist,
        [
            (
                "the containers run as they are made and again as each read they open answers",
                ["LiveReadContainer": [.body: 4]]
            ),
            (
                "the navigation bar and swipe target update as the sheet closes and the playlist page opens",
                [
                    "IosNavBar": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
        ]
    )
}
