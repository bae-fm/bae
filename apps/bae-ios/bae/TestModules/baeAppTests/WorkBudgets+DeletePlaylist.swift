import BaeKitViews

/// The exceptions to the default budgets for `.deletePlaylist`.
extension WorkBudgets {
    static let deletePlaylistExceptions: [Exception] = exceptions(
        of: .deletePlaylist,
        [
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 2],
                ]
            ),
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "LiveReadContainer": [.body: 8]
                ]
            ),
            (
                "the head and entries reads update when the playlist is deleted",
                [
                    "DetailReadContainer": [.body: 2]
                ]
            ),
        ]
    )
}
