extension WorkBudgets {
    static let ungroupAlbumsExceptions = exceptions(
        of: .ungroupAlbums,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
