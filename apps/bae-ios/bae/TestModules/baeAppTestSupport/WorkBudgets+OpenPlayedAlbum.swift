import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a play's album opens, by why.
    static let openPlayedAlbumExceptions: [Exception] = exceptions(
        of: .history(.openPlayedAlbum),
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action and when its reads answer; its bar and swipe back run again with it",
                [
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 3],
                    "IosNavBar": [.body: 5],
                    "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads answer, which change what the page, its bar and its More menu show",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumMenuFace": [.body: 2],
                    "IosAlbumPageContent": [.body: 2],
                    "IosMoreMenu": [.body: 2],
                ]
            ),
        ]
    )
}
