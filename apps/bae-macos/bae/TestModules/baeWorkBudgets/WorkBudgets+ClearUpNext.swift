import BaeKitViews

extension WorkBudgets {
    static let clearUpNextTurns = TurnException(
        interaction: .clearUpNext,
        turns: 5,
        reason:
            "The Clear button shows its press and release. The queue status and Up next rows arrive separately."
    )

    static let clearUpNextExceptions = exceptions(
        of: .clearUpNext,
        [
            (
                "Artwork re-evaluates as the queue or reveal installs the view at its new size.",
                [
                    "Artwork": [.body: 5]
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
