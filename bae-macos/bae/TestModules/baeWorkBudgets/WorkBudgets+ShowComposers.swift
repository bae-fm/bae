import BaeKitViews

extension WorkBudgets {
    static let showComposersTurns = TurnException(
        interaction: .showComposers,
        turns: 4,
        reason:
            "the window lays out as the view changes, and again as the new view's list and first page answer"
    )
    static let showComposersExceptions = exceptions(
        of: .showComposers,
        [
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "BrowseList": [.body: 2],
                    "LibraryView": [.body: 3],
                ]
            ),
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 8],
                    "MacMenuOpener": [.body: 8],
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
