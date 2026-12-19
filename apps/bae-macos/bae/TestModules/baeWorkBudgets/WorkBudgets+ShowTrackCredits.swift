import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .showTrackCredits,
        turns: 3,
        reason:
            "the window lays out again at each step as the menu closes and the popover opens and reads the credits"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .showTrackCredits,
        [
            (
                "the popover draws once while it reads the track's credits and again to show them",
                ["MacTrackCredits": [.body: 2]]
            )
        ]
    )
}
