import BaeKitViews

extension WorkBudgets {
    static let previewMergeTurns = TurnException(
        interaction: .previewMerge,
        turns: 4,
        reason:
            "the window lays out again at each step as the sheet's step changes and the merge preview answers"
    )

    static let previewMergeExceptions = exceptions(
        of: .previewMerge,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "PrimaryButtonStyle.Face": [.body: 3]
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "SubscriptionReader": [.body: 3]
                ]
            ),
        ]
    )
}
