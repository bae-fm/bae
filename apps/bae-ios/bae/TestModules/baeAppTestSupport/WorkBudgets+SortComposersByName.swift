extension WorkBudgets {
    static let sortComposersByNameExceptions = exceptions(
        of: .sortComposersByName,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
