import BaeKitViews

extension WorkBudgets {
    static let browsePersonSourcesTurns = TurnException(
        interaction: .browsePersonSources,
        turns: 4,
        reason:
            "the window lays out again at each step as the pictures sheet opens over the editor and reads the sources' pictures"
    )

    static let browsePersonSourcesExceptions = exceptions(
        of: .browsePersonSources,
        [
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "MacPictureSources": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            )
        ]
    )
}
