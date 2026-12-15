import BaeKitViews

extension WorkBudgets {
    static let changeAlbumSortFieldTurns = TurnException(
        interaction: .changeAlbumSortField,
        turns: 6,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
    static let changeAlbumSortFieldExceptions = exceptions(
        of: .changeAlbumSortField,
        [
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            ),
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
                    "MacCheckbox": [.body: 3],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 5],
                ]
            ),
        ]
    )
}
