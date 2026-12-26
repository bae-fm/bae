extension WorkBudgets {
    static let sortAlbumsByArtistExceptions = exceptions(
        of: .sortAlbumsByArtist,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
