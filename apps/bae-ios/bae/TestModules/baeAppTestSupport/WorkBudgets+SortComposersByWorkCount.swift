extension WorkBudgets {
    static let sortComposersByWorkCountExceptions = exceptions(
        of: .sortComposersByWorkCount,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
