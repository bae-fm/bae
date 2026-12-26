extension WorkBudgets {
    static let groupAlbumsByArtistExceptions = exceptions(
        of: .groupAlbumsByArtist,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
