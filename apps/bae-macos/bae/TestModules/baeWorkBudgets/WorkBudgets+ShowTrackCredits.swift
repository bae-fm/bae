import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .showTrackCredits,
        turns: 3,
        reason:
            "the window lays out again at each step as the menu closes and the popover opens and reads the credits; some runs split the steps over two turns more"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .showTrackCredits,
        [
            (
                "these views run their bodies again at each step as the menu closes and the popover opens and reads the credits",
                [
                    "MacTrackCredits": [.body: 3]
                ]
            )
        ]
    )
}
