extension WorkBudgets {
    static let cancelSearchTurns = TurnException(
        interaction: .cancelSearch,
        turns: 3,
        reason:
            "The search results leave, then the restored grid lays out when its count and window answer"
    )

    static let cancelSearchExceptions = exceptions(
        of: .cancelSearch,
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
                "Cancel clears the text and ends search focus as IosLibraryScreen restores the library bar",
                ["IosLibraryScreen": [.body: 4]]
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
