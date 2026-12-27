import BaeKitViews

extension WorkBudgets {
    static let removePlaylistEntryExceptions = exceptions(
        of: .queueAndPlaylists(.removePlaylistEntry),
        [
            (
                "the entries show without the removed one, and the rows after it take their new numbers",
                [
                    "PlaylistEntriesSection": [.body: 2],
                    "PlaylistEntryList": [.body: 2],
                    "PlaylistEntryRow": [.body: 5],
                ]
            )
        ]
    )
}
