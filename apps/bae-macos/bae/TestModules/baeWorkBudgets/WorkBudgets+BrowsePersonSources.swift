import BaeKitViews

extension WorkBudgets {
    static let browsePersonSourcesTurns = TurnException(
        interaction: .personPictures(.browsePersonSources),
        turns: 5,
        reason:
            "the window lays out again at each step as the pictures sheet opens over the editor, reads the sources' pictures and shows a source's section and the line for the source still asked"
    )

    static let browsePersonSourcesExceptions = exceptions(
        of: .personPictures(.browsePersonSources),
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
