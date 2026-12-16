extension WorkBudgets {
    static let searchWithNoMatchesExceptions = exceptions(
        of: .searchWithNoMatches,
        [
            (
                "SearchResultsContainer starts its read and builds results when the read answers",
                ["SearchResultsContainer": [.body: 2]]
            )
        ]
    )
}
