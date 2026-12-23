import BaeKitViews

/// The exceptions to the default budgets for `.makePlaylist`.
extension WorkBudgets {
    static let makePlaylistExceptions: [Exception] = exceptions(
        of: .makePlaylist,
        [
            (
                "the containers run as they are made and as each read they open answers, and again as the playlists and their count under the sheet answer with the new playlist before the write returns",
                ["LiveReadContainer": [.body: 9]]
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
