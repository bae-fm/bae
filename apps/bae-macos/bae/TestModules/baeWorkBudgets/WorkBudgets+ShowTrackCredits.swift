import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .showTrackCredits,
        turns: 4,
        reason:
            "the window lays out again at each step as the menu closes and the popover opens and reads the credits; some runs split the steps over two turns more, and some draw the popover's credits a second time"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .showTrackCredits,
        [
            (
                "these views run their bodies again at each step as the menu closes and the popover opens and reads the credits",
                [
                    // ceilings: some runs draw the popover's credits a second
                    // time
                    "LinkedNamesText": [.body: 2],
                    "MacCreditRow": [.body: 2],
                    "MacCreditSection": [.body: 2],
                    "MacCreditSections": [.body: 2],
                    "MacLinkText": [.body: 2],
                    "MacPeopleText": [.body: 2],
                    "MacTrackCredits": [.body: 4],
                ]
            )
        ]
    )
}
