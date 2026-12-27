import BaeKitViews

extension WorkBudgets {
    static let movePlaylistEntryExceptions = exceptions(
        of: .queueAndPlaylists(.movePlaylistEntry),
        [
            (
                "the dragged row fades as it lifts, the rows draw the order the drop wrote without numbers as it is let go, and draw the stored order and their numbers as the write returns",
                [
                    "Artwork": [.body: 10],
                    "MacTrackRow": [.body: 10],
                    "PlaylistEntryList": [.body: 4],
                    "PlaylistEntryRow": [.body: 10],
                ]
            )
        ]
    )
}
