import BaeKitViews

extension WorkBudgets {
    static let goBackFromSeeAllTurns = TurnException(
        interaction: .goBackFromSeeAll,
        turns: 3,
        reason:
            "the window lays out again at each step as the whole list gives way to the page and the page's reads answer again"
    )

    static let goBackFromSeeAllExceptions = exceptions(
        of: .goBackFromSeeAll,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 25]
                ]
            )
        ]
    )
}
