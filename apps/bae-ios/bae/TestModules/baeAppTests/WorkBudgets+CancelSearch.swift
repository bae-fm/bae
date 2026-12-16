extension WorkBudgets {
    static let cancelSearchExceptions = exceptions(
        of: .cancelSearch,
        [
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
