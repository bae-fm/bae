import BaeKitViews

extension WorkBudgets {
    static let clearUpNextTurns = TurnException(
        interaction: .clearUpNext,
        turns: 3,
        reason:
            "The queue status and the Up next rows arrive separately before the table removes the rows."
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
