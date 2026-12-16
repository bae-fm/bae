extension WorkBudgets {
    static let ungroupAlbumsTurns = TurnException(
        interaction: .ungroupAlbums,
        turns: 3,
        reason:
            "The menu changes the grid layout and the list places its tiles when the replacement window answers"
    )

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
