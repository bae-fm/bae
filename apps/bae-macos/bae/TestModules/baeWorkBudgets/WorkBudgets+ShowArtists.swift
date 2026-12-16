import BaeKitViews

extension WorkBudgets {
    static let showArtistsTurns = TurnException(
        interaction: .showArtists,
        turns: 4,
        reason:
            "the window lays out as the view changes, and again as the new view's list and first page answer"
    )
    static let showArtistsExceptions = exceptions(
        of: .showArtists,
        [
            (
                "The Library redraws as the artist list arrives, and its pictures redraw after their image reads.",
                [
                    "Artwork": [.body: 10],
                    "LibraryView": [.body: 2],
                ]
            )
        ]
    )
}
