import BaeKitViews

extension WorkBudgets {
    static let openDetailsTurns = TurnException(
        interaction: .details(.open),
        turns: 3,
        reason:
            "the window lays out again at each step as the Details sheet opens and reads; some runs split the steps over two turns more"
    )

    static let openDetailsExceptions = exceptions(
        of: .details(.open),
        [
            (
                "these views run their bodies again at each step as the Details sheet opens and reads",
                [
                    "MacReleaseDetails": [.body: 2],
                    "MacReleaseDetailsContainer": [.body: 2],
                ]
            )
        ]
    )
}
