import BaeKitViews

extension WorkBudgets {
    static let goBackFromSeeAllTurns = TurnException(
        interaction: .goBackFromSeeAll,
        turns: 5,
        reason:
            "the window lays out again at each step as the whole list gives way to the page and the page's reads answer again"
    )

    static let goBackFromSeeAllExceptions = exceptions(
        of: .goBackFromSeeAll,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 25]
                ]
            ),
        ]
    )
}
