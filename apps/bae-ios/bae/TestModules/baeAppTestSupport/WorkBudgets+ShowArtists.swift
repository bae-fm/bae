extension WorkBudgets {
    static let showArtistsExceptions = exceptions(
        of: .showArtists,
        [
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            (
                "The artists list draws placeholders as its count answers and then replaces them with the arriving rows",
                ["KeptListRows": [.body: 2]]
            ),
            (
                "PaginatedListContainer builds before its task opens the artists list and runs again when it shows that list",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
