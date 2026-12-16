extension WorkBudgets {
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
