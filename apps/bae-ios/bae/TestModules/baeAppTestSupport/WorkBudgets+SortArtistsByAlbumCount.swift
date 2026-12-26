extension WorkBudgets {
    static let sortArtistsByAlbumCountExceptions = exceptions(
        of: .sortArtistsByAlbumCount,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
