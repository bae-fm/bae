extension WorkBudgets {
    static let sortAlbumsByTitleExceptions = exceptions(
        of: .sortAlbumsByTitle,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
