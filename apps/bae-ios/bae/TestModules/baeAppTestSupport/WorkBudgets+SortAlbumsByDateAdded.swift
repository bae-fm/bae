extension WorkBudgets {
    static let sortAlbumsByDateAddedExceptions = exceptions(
        of: .sortAlbumsByDateAdded,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
