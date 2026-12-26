extension WorkBudgets {
    static let reverseComposerSortExceptions = exceptions(
        of: .reverseComposerSort,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
