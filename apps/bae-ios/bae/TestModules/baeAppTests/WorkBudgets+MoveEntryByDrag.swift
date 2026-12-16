import BaeKitViews

/// The exceptions to the default budgets for `.moveEntryByDrag`.
extension WorkBudgets {
    static let moveEntryByDragExceptions: [Exception] = exceptions(
        of: .moveEntryByDrag,
        [
            (
                "the page's header, its buttons and its entries run as the page is made and again as its head read and its entries read answer",
                [
                    "IosButton": [.body: 3],
                    "IosPageHead": [.body: 3],
                    "IosPlaylistHeader": [.body: 3],
                    "PlaylistEntries": [.body: 3],
                ]
            ),
            (
                "each entry's row, its track menu and its row view run as the page is made and again as the entries read answers and the playlist reads of the track menus answer",
                [
                    "IosTrackMenuItems": [.body: 9],
                    "IosTrackRow": [.body: 9],
                    "TrackRow": [.body: 9],
                ]
            ),
        ]
    )
}
