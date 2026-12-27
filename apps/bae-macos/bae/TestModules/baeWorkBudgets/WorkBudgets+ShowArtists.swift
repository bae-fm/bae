import BaeKitViews

extension WorkBudgets {
    static let showArtistsTurns = TurnException(
        interaction: .libraryGrid(.showArtists),
        turns: 4,
        reason:
            "the window lays out as the view changes, and again as the new view's list and first page answer"
    )
    static let showArtistsExceptions = exceptions(
        of: .libraryGrid(.showArtists),
        [
            (
                "The Library redraws as the artist list arrives, and each row redraws its artwork placeholder.",
                [
                    "LibraryView": [.body: 2]
                ]
            )
        ]
    )
}
