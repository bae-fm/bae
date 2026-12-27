import BaeKitViews

extension WorkBudgets {
    static let retryFailedHistoryTurns = TurnException(
        interaction: .history(.retryFailedHistory),
        turns: 3,
        reason:
            "The failure gives way to a blank pane while History reads again, and the count and plays answer in turns of their own"
    )

    static let retryFailedHistoryExceptions = exceptions(
        of: .history(.retryFailedHistory),
        [
            (
                "History clears the failure as it reads again, then shows the plays",
                [
                    "HistoryPlays": [.body: 2],
                    "MacHistoryPage": [.body: 2],
                ]
            )
        ]
    )
}
