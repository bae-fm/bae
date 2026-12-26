extension WorkBudgets {
    static let cancelSearchExceptions = exceptions(
        of: .cancelSearch,
        [
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            albumRowsArrival,
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
