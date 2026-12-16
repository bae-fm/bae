import BaeKitViews

/// The exceptions to the default budgets for `.makePlaylist`.
extension WorkBudgets {
    static let makePlaylistTurns = TurnException(
        interaction: .makePlaylist,
        turns: 13,
        reason:
            "Done sends the create call and closes the sheet while the new page opens, and the page's head read, entries read and covers answer, each laying the window out in a turn of its own"
    )

    static let makePlaylistExceptions: [Exception] = exceptions(
        of: .makePlaylist,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the containers run as they are made and again as each read they open answers",
                [
                    "DetailReadContainer": [.body: 5],
                    "LiveReadContainer": [.body: 4],
                ]
            ),
            (
                "the page's screen, its bar, its menus, its swipe back and the now playing bar run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 5],
                    "IosNowPlayingBarContainer": [.body: 3],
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
