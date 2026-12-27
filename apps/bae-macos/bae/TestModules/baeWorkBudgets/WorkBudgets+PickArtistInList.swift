import BaeKitViews

extension WorkBudgets {
    static let pickArtistInListTurns = TurnException(
        interaction: .personAndWorkPages(.pickArtistInList),
        turns: 5,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio and sections each answer, and as the page takes the column's width for its tiles"
    )

    static let pickArtistInListExceptions = exceptions(
        of: .personAndWorkPages(.pickArtistInList),
        [
            (
                "a person's page and its own pictures draw as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "Artwork": [.body: 17],
                    "MacPersonPage": [.body: 5],
                ]
            ),
            rowsTakeTheirIds,
        ]
    )
}
