import BaeKitViews

extension WorkBudgets {
    static let turnOffQueueShuffleExceptions = exceptions(
        of: .queueAndPlaylists(.turnOffQueueShuffle),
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
                    "MacPlaybackQueueContainer": [.body: 2]
                ]
            ),
            (
                "The queue pane re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "MacPlaybackQueue": [.body: 2]
                ]
            ),
        ]
    )
}
