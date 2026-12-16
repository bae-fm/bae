import BaeKitViews

/// The window lays out in more turns than the default as a play's album opens.
extension WorkBudgets {
    static let openPlayedAlbumTurns = TurnException(
        interaction: .openPlayedAlbum,
        turns: 8,
        reason:
            "the tap's push, the answers of the page's reads and of its storage read, and the covers' decodes lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as a play's album opens, by why.
    static let openPlayedAlbumExceptions: [Exception] = exceptions(
        of: .openPlayedAlbum,
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action and when its reads answer; its bar and swipe back run again with it",
                [
                    "AlbumScreen": [.body: 5],
                    "IosDetailScreen": [.body: 5],
                    "IosNavBar": [.body: 8],
                    "IosScreen": [.body: 7],
                    "IosSwipeBack": [.body: 6],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads answer, which change what the page, its bar and its More menu show",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "AlbumReleaseDetailsContainer": [.body: 2],
                    "DetailReadContainer": [.body: 2],
                    "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2],
                    "IosButtonLabel": [.body: 2],
                    "IosMoreMenu": [.body: 2],
                    "IosPageHead": [.body: 2],
                ]
            ),
            (
                "the page opens over History, whose screen, plays and pull-down run again with the push, and its track rows, their menus and their person pictures run again as the page's reads answer",
                [
                    "AlbumPageContainer": [.body: 2],
                    "Avatar": [.body: 8],
                    "HistoryPlays": [.body: 3],
                    "IosListHeading": [.body: 9],
                    "IosHistory": [.body: 2],
                    "IosPullDownButton": [.body: 2],
                    "IosTrackMenuItems": [.body: 6],
                    "IosTrackMenuLayer": [.body: 3],
                    "IosTrackRow": [.body: 44],
                    "LiveReadContainer": [.body: 3],
                    "TrackMenuHost": [.body: 3],
                    "TrackRow": [.body: 44],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the playing bar runs again for its cover and the playing track's values",
                [
                    "Artwork": [.body: 4],
                    "IosNowPlayingBarContainer": [.body: 4],
                ]
            ),
        ]
    )
}
