extension WorkBudgets {
    static let sortComposersByReleaseCountTurns = TurnException(
        interaction: .sortComposersByReleaseCount,
        turns: 3,
        reason:
            "The menu changes the list request and the window lays out again when the replacement count and rows answer"
    )

    static let sortComposersByReleaseCountExceptions = exceptions(
        of: .sortComposersByReleaseCount,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
