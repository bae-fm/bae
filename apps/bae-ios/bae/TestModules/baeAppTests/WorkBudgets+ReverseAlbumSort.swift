extension WorkBudgets {
    static let reverseAlbumSortExceptions = exceptions(
        of: .reverseAlbumSort,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
