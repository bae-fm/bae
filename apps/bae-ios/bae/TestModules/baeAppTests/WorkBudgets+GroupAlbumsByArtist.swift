extension WorkBudgets {
    static let groupAlbumsByArtistTurns = TurnException(
        interaction: .groupAlbumsByArtist,
        turns: 3,
        reason:
            "The menu changes the grid layout and the list places its tiles when the replacement window answers"
    )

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
