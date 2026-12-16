import BaeKitViews

/// The exceptions to the default budgets for `.openPlaylist`.
extension WorkBudgets {
    static let openPlaylistTurns = TurnException(
        interaction: .openPlaylist,
        turns: 6,
        reason:
            "the tap's change, the answers of the reads it starts and the covers' decodes lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    static let openPlaylistExceptions: [Exception] = exceptions(
        of: .openPlaylist,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 8]
                ]
            ),
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "DetailReadContainer": [.body: 5],
                    "LiveReadContainer": [.body: 4],
                ]
            ),
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 5],
                    "IosNowPlayingBarContainer": [.body: 2],
                    "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                    "IosTrackMenuLayer": [.body: 2],
                    "PlaylistScreen": [.body: 4],
                    "TrackMenuHost": [.body: 3],
                ]
            ),
        ]
    )
}
