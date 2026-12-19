import BaeKitViews

extension WorkBudgets {
    static let movePlaylistEntryExceptions = exceptions(
        of: .movePlaylistEntry,
        [
            (
                "the dragged row fades, the rows drop their numbers in the new order as the entry is let go, and take their new numbers as the read answers",
                [
                    "Artwork": [.body: 7],
                    "MacTrackRow": [.body: 7],
                    "PlaylistEntryList": [.body: 3],
                    "PlaylistEntryRow": [.body: 7],
                ]
            )
        ]
    )
}
