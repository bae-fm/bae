extension WorkBudgets {
    static let removeAlbumSortCriterionTurns = TurnException(
        interaction: .removeAlbumSortCriterion,
        turns: 6,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
}
