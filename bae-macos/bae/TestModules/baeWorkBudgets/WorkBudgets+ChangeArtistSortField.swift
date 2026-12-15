import BaeKitViews

extension WorkBudgets {
    static let changeArtistSortFieldTurns = TurnException(
        interaction: .changeArtistSortField,
        turns: 3,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
    static let changeArtistSortFieldExceptions = exceptions(
        of: .changeArtistSortField,
        [
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 6],
                ]
            ),
            (
                "the heading's controls draw as the choice reaches them, and again as the list's reads answer",
                [
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 5],
                ]
            ),
        ]
    )
}
