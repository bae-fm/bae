import BaeKitViews

extension WorkBudgets {
    static let chooseReleaseTurns = TurnException(
        interaction: .chooseRelease,
        turns: 5,
        reason:
            "the window lays out again at each step as the page changes to the other release; some runs split the steps over two turns more"
    )

    static let chooseReleaseExceptions = exceptions(
        of: .chooseRelease,
        [
            (
                "these views run their bodies again at each step as the page changes to the other release",
                [
                    "Artwork": [.body: 2]
                ]
            )
        ]
    )
}
