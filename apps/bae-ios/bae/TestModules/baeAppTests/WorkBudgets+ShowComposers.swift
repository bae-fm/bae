extension WorkBudgets {
    static let showComposersExceptions = exceptions(
        of: .showComposers,
        [
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            (
                "PaginatedListContainer builds before its task opens the composers list and runs again when it shows that list",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
