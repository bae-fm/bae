import BaeKitViews

extension WorkBudgets {
    static let openSeeAllTurns = TurnException(
        interaction: .openSeeAll,
        turns: 39,
        reason:
            "the window lays out as the whole list replaces the page and its tiles arrive"
    )

    static let openSeeAllExceptions = exceptions(
        of: .openSeeAll,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 70]
                ]
            )
        ]
    )
}
