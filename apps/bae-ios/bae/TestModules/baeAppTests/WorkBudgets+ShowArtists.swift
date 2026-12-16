extension WorkBudgets {
    static let showArtistsExceptions = exceptions(
        of: .showArtists,
        [
            (
                "ArtistRows records its shortest row so it can size its read window",
                ["ArtistRows": [.body: 2]]
            ),
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            (
                "PaginatedListContainer builds before its task opens the artists list and runs again when it shows that list",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
