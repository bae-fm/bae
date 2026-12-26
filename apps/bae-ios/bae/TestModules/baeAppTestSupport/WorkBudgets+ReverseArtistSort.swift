extension WorkBudgets {
    static let reverseArtistSortExceptions = exceptions(
        of: .reverseArtistSort,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
