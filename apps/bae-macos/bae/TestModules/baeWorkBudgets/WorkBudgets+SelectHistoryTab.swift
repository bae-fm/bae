import BaeKitViews

extension WorkBudgets {
    static let selectHistoryTabTurns = TurnException(
        interaction: .selectHistoryTab,
        turns: 4,
        reason:
            "The pane mounts History and lays it out again as the count and the plays arrive."
    )

    static let selectHistoryTabExceptions = exceptions(
        of: .selectHistoryTab,
        [
            (
                "History rebuilds as its count and the first screen of plays arrive.",
                [
                    "HistoryContent": [.body: 2]
                ]
            )
        ]
    )
}
