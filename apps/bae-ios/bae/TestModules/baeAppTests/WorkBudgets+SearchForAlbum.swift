extension WorkBudgets {
    static let searchForAlbumExceptions = exceptions(
        of: .searchForAlbum,
        [
            (
                "SearchResultsContainer starts its read and builds results when the read answers",
                ["SearchResultsContainer": [.body: 2]]
            )
        ]
    )
}
