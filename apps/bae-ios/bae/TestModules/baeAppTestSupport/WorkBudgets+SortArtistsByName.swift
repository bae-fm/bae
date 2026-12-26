extension WorkBudgets {
    static let sortArtistsByNameExceptions = exceptions(
        of: .sortArtistsByName,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
