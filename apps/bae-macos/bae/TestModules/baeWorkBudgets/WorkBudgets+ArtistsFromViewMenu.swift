import BaeKitViews

extension WorkBudgets {
    static let artistsFromViewMenuTurns = TurnException(
        interaction: .libraryGrid(.artistsFromViewMenu),
        turns: 4,
        reason:
            "the window lays out as the view changes, and again as the artist list and its first page answer"
    )

    static let artistsFromViewMenuExceptions = exceptions(
        of: .libraryGrid(.artistsFromViewMenu),
        [
            (
                "the Library draws the Artists view's name, then the artist list as its read answers",
                [
                    "LibraryView": [.body: 2]
                ]
            )
        ]
    )
}
