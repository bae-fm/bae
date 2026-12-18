import BaeKitViews

extension WorkBudgets {
    static let removeAlbumSortCriterionTurns = TurnException(
        interaction: .removeAlbumSortCriterion,
        turns: 7,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
    static let removeAlbumSortCriterionExceptions = exceptions(
        of: .removeAlbumSortCriterion,
        [
            (
                "the grid draws as the new list shows, and again as it draws the new list in the old one's place",
                ["MacAlbumGrid": [.body: 2]]
            )
        ]
    )
}
