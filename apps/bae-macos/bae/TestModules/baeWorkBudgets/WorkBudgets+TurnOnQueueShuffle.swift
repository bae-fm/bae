import BaeKitViews

extension WorkBudgets {
    static let turnOnQueueShuffleTurns = TurnException(
        interaction: .turnOnQueueShuffle,
        turns: 6,
        reason:
            "The shuffle button shows its press and release, then the new count and rows replace the old upcoming order."
    )

    static let turnOnQueueShuffleExceptions = exceptions(
        of: .turnOnQueueShuffle,
        [
            (
                "Artwork re-evaluates as the queue or reveal installs the view at its new size.",
                [
                    "Artwork": [.body: 5]
                ]
            ),
            (
                "The icon style re-evaluates for its pressed state and for the new shuffle tint.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 5]
                ]
            ),
            (
                "The queue container re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContainer": [.body: 2]
                ]
            ),
            (
                "The queue pane re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContent": [.body: 2]
                ]
            ),
        ]
    )
}
