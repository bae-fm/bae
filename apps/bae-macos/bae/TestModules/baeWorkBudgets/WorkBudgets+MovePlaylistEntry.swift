import BaeKitViews

extension WorkBudgets {
    static let movePlaylistEntryTurns = TurnException(
        interaction: .movePlaylistEntry,
        turns: 3,
        reason:
            "the window lays out again as the entry lifts, as the drop writes and as the read answers"
    )

    static let movePlaylistEntryExceptions = exceptions(
        of: .movePlaylistEntry,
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
