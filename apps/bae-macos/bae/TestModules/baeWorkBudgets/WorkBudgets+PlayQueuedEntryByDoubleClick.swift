import BaeKitViews

extension WorkBudgets {
    static let playQueuedEntryByDoubleClickExceptions = exceptions(
        of: .queueAndPlaylists(.playQueuedEntryByDoubleClick),
        [
            (
                "The row redraws when it is picked, and the player and queue card show the new artwork.",
                ["Artwork": [.body: 5]]
            ),
            (
                "The seek bar reads the next track before its timeline arrives.",
                ["PlaybackProgressView": [.body: 2]]
            ),
            (
                "The pane updates for playback, the queue rows and the empty status.",
                [
                    "MacPlaybackQueueContainer": [.body: 3],
                    "MacPlaybackQueue": [.body: 3],
                ]
            ),
        ]
    )
}
