import BaeKitViews

extension WorkBudgets {
    static let pickArtistInListTurns = TurnException(
        interaction: .pickArtistInList,
        turns: 19,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio and sections each answer, as the page takes the column's width for its tiles, and once for each of its 12 covers as the cover decodes"
    )

    static let pickArtistInListExceptions = exceptions(
        of: .pickArtistInList,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 29]
                ]
            ),
        ]
    )
}
