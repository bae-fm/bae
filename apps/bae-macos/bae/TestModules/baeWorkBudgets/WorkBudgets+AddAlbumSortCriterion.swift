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
                "The Library redraws as the criterion appears and the replacement list arrives.",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            )
        ]
    )
}
