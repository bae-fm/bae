import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a play's album opens, by why.
    static let openPlayedAlbumExceptions: [Exception] = exceptions(
        of: .openPlayedAlbum,
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action and when its reads answer; its bar and swipe back run again with it",
                [
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 4],
                    "IosNavBar": [.body: 5],
                    "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads answer, which change what the page, its bar and its More menu show",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2],
                    "IosMoreMenu": [.body: 2],
                    "IosPageHead": [.body: 2],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the playing bar runs again for its cover and the playing track's values",
                [
                    "IosNowPlayingBarContainer": [.body: 2]
                ]
            ),
        ]
    )
}
