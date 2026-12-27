import BaeKitViews

extension WorkBudgets {
    static let previewMergeTurns = TurnException(
        interaction: .personSheet(.previewMerge),
        turns: 4,
        reason:
            "the window lays out again at each step as the sheet's step changes and the merge preview answers"
    )

    static let previewMergeExceptions = exceptions(
        of: .personSheet(.previewMerge),
        [
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "SubscriptionReader": [.body: 2]
                ]
            )
        ]
    )
}
