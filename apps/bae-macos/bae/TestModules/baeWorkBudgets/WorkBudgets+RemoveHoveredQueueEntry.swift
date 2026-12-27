import BaeKitViews

extension WorkBudgets {
    static let removeHoveredQueueEntryExceptions = exceptions(
        of: .queueAndPlaylists(.removeHoveredQueueEntry),
        [
            (
                "The row shows Remove on hover. If the table reuses the cell, the row then shows the next track under the pointer.",
                [
                    "MacQueueRow": [.body: 2],
                    "MacTrackRow": [.body: 2],
                ]
            ),
            (
                "The Remove button draws its pressed and released appearances.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            ),
            (
                "The queue status and the entry list arrive separately.",
                [
                    "MacPlaybackQueueContainer": [.body: 2],
                    "MacPlaybackQueue": [.body: 2],
                ]
            ),
        ]
    )
}
