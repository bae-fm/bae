extension WorkBudgets {
    static let reverseAlbumSortTurns = TurnException(
        interaction: .reverseAlbumSort,
        turns: 3,
        reason:
            "The menu changes the list request and the window lays out again when the replacement count and rows answer"
    )

    static let reverseAlbumSortExceptions = exceptions(
        of: .reverseAlbumSort,
        [
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
