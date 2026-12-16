import BaeKitViews

/// The exceptions to the default budgets for `.removePlaylistEntry`.
extension WorkBudgets {
    static let removePlaylistEntryTurns = TurnException(
        interaction: .removePlaylistEntry,
        turns: 3,
        reason:
            "the removal's answer changes the entries read, whose new list lays the window out again, as the menu closes"
    )

    static let removePlaylistEntryExceptions: [Exception] = exceptions(
        of: .removePlaylistEntry,
        [
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "DetailReadContainer": [.body: 3],
                    "LiveReadContainer": [.body: 2],
                ]
            ),
            (
                "the page's header, its buttons and its entries run as the page is made and again as its head read and its entries read answer",
                [
                    "IosButton": [.body: 2],
                    "IosPageHead": [.body: 2],
                    "IosPlaylistHeader": [.body: 2],
                    "PlaylistEntries": [.body: 2],
                ]
            ),
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosScreen": [.body: 2],
                    "PlaylistScreen": [.body: 2],
                    "TrackMenuHost": [.body: 2],
                ]
            ),
            (
                "each entry's row, its track menu and its row view run as the page is made and again as the entries read answers and the playlist reads of the track menus answer",
                [
                    "IosTrackMenuItems": [.body: 5],
                    "IosTrackRow": [.body: 8],
                    "TrackRow": [.body: 5],
                ]
            ),
        ]
    )
}
