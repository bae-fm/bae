import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .albumDetail(.showTrackCredits),
        turns: 4,
        reason:
            "the menu's panel lays out as it opens, and the window lays out again at each step as the menu closes and the popover opens and reads the credits"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .albumDetail(.showTrackCredits),
        [
            (
                "the popover draws once while it reads the track's credits and again to show them",
                ["MacTrackCredits": [.body: 2]]
            )
        ]
    )
}
