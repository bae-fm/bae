import BaeKitViews

extension WorkBudgets {
    static let dropTracksOnEmptyQueueTurns = TurnException(
        interaction: .queueAndPlaylists(.dropTracksOnEmptyQueue),
        turns: 3,
        reason:
            "The window lays out as core takes the tracks, then the queue's status and its rows arrive in separate turns."
    )

    static let dropTracksOnEmptyQueueExceptions = exceptions(
        of: .queueAndPlaylists(.dropTracksOnEmptyQueue),
        [
            (
                "The queue container re-evaluates when the status and the rows arrive separately.",
                ["MacPlaybackQueueContainer": [.body: 2]]
            ),
            (
                "The queue pane re-evaluates when the status and the rows arrive separately.",
                ["MacPlaybackQueue": [.body: 2]]
            ),
            (
                "Each of the two rows shows a placeholder once the status counts it, then its entry once the rows arrive.",
                ["QueueEntryRowView": [.body: 4]]
            ),
            (
                "The host of the heading draws once, and the host of each of the two rows draws its placeholder and then its entry.",
                ["ModalHosted": [.body: 5]]
            ),
        ]
    )
}
