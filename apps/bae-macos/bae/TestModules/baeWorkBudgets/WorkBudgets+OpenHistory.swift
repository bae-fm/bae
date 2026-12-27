import BaeKitViews

extension WorkBudgets {
    static let openHistoryTurns = TurnException(
        interaction: .history(.openHistory),
        turns: 5,
        reason:
            "The side pane opens, History receives its count and plays in separate turns, and the covers finish loading"
    )

    static let openHistoryExceptions = exceptions(
        of: .history(.openHistory),
        [
            (
                "History first loads, then shows the plays",
                [
                    "MacHistoryPage": [.body: 2]
                ]
            )
        ]
    )
}
