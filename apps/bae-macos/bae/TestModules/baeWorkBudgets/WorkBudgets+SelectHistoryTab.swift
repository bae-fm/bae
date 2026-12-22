import BaeKitViews

extension WorkBudgets {
    static let selectHistoryTabExceptions = exceptions(
        of: .selectHistoryTab,
        [
            (
                "History rebuilds as its count and the first screen of plays arrive.",
                [
                    "MacHistoryPage": [.body: 2]
                ]
            )
        ]
    )
}
