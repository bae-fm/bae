import BaeKitViews

extension WorkBudgets {
    static let playQueuedEntryByDoubleClickTurns = TurnException(
        interaction: .playQueuedEntryByDoubleClick,
        turns: 6,
        reason:
            "The row picks the track on click, then playback, the timeline and the queue update separately."
    )

    static let playQueuedEntryByDoubleClickExceptions = exceptions(
        of: .playQueuedEntryByDoubleClick,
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
                    "QueueTabContainer": [.body: 3],
                    "QueueTabContent": [.body: 3],
                ]
            ),
        ]
    )
}
