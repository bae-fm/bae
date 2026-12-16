import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromPersonPageTurns = TurnException(
        interaction: .openAlbumFromPersonPage,
        turns: 8,
        reason:
            "the window lays out again at each step as the artist's page gives way to the album grid and the grid opens the album"
    )

    static let openAlbumFromPersonPageExceptions = exceptions(
        of: .openAlbumFromPersonPage,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacAlbumGrid": [.body: 5]
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
        ]
    )
}
