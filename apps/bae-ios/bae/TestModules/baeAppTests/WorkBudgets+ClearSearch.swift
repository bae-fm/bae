extension WorkBudgets {
    static let clearSearchTurns = TurnException(
        interaction: .clearSearch,
        turns: 3,
        reason:
            "The search results leave, then the restored grid lays out when its count and window answer"
    )

    static let clearSearchExceptions = exceptions(
        of: .clearSearch,
        [
            (
                "AlbumGrid records the shortest tile so it can size its read window",
                ["AlbumGrid": [.body: 2]]
            ),
            (
                "AlbumGrid records the tile height and rebuilds its grid to fit the read window",
                ["IosAlbumGrid": [.body: 2]]
            ),
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
