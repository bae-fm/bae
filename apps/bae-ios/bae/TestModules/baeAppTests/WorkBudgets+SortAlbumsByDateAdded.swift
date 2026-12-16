extension WorkBudgets {
    static let sortAlbumsByDateAddedTurns = TurnException(
        interaction: .sortAlbumsByDateAdded,
        turns: 3,
        reason:
            "The menu changes the list request and the window lays out again when the replacement count and rows answer"
    )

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
