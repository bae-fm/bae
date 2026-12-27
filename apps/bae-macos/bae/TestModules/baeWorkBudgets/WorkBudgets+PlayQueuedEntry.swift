import BaeKitViews

extension WorkBudgets {
    static let playQueuedEntryTurns = TurnException(
        interaction: .queueAndPlaylists(.playQueuedEntry),
        turns: 3,
        reason:
            "The menu's panel lays out as it opens, the window as the menu opens and closes, then the playing track, timeline, queue status and rows update in separate turns."
    )

    static let playQueuedEntryExceptions = exceptions(
        of: .queueAndPlaylists(.playQueuedEntry),
        [
            (
                "The player and queue card show the new artwork as the queued row leaves.",
                ["Artwork": [.body: 5]]
            ),
            (
                "The playing track changes before its new timeline arrives.",
                [
                    "PlaybackProgressView": [.body: 2]
                ]
            ),
            (
                "The queue container re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "MacPlaybackQueueContainer": [.body: 3]
                ]
            ),
            (
                "The queue pane re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "MacPlaybackQueue": [.body: 3]
                ]
            ),
        ]
    )
}
