import BaeKitViews

extension WorkBudgets {
    static let openHistoryTurns = TurnException(
        interaction: .openHistory,
        turns: 5,
        reason:
            "The side pane opens, History receives its count and plays in separate turns, and the covers finish loading"
    )

    static let openHistoryExceptions = exceptions(
        of: .openHistory,
        [
            (
                "History first loads, then shows the plays",
                [
                    "HistoryContent": [.body: 2]
                ]
            ),
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
        ]
    )
}
