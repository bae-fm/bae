import BaeKitViews

extension WorkBudgets {
    static let addAlbumSortCriterionTurns = TurnException(
        interaction: .addAlbumSortCriterion,
        turns: 6,
        reason:
            "The window lays out as the chooser opens and closes, the new pill appears, and the replacement list answers."
    )
    static let addAlbumSortCriterionExceptions = exceptions(
        of: .addAlbumSortCriterion,
        [
            (
                "the grid draws as the new list shows, and again as it draws the new list in the old one's place",
                ["MacAlbumGrid": [.body: 2]]
            )
        ]
    )
}
