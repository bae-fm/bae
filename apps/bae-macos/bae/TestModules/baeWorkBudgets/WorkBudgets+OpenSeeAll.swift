import BaeKitViews

extension WorkBudgets {
    static let openSeeAllTurns = TurnException(
        interaction: .openSeeAll,
        turns: 28,
        reason:
            "the window lays out again at each step as the page gives way to the whole list, as the list's count and each page of its tiles answer, and as the list takes the column's width"
    )

    static let openSeeAllExceptions = exceptions(
        of: .openSeeAll,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacPersonSeeAll": [.body: 2],
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 50]
                ]
            ),
        ]
    )
}
