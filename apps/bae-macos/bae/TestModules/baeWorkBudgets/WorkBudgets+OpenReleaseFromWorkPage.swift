import BaeKitViews

extension WorkBudgets {
    static let openReleaseFromWorkPageTurns = TurnException(
        interaction: .openReleaseFromWorkPage,
        turns: 8,
        reason:
            "the window lays out as the grid takes the page's place, scrolls to the album and opens its detail"
    )

    static let openReleaseFromWorkPageExceptions = exceptions(
        of: .openReleaseFromWorkPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4],
                ]
            ),
            (
                "the grid draws as it takes the page's place, scrolls to the album and opens its detail",
                [
                    "MacAlbumGrid": [.body: 5],
                ]
            ),
        ]
    )
}
