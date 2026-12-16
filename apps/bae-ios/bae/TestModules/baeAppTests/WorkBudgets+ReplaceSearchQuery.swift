extension WorkBudgets {
    static let replaceSearchQueryExceptions = exceptions(
        of: .replaceSearchQuery,
        [
            (
                "SearchResultsContainer updates when the text changes and again when the read gives the replacement results.",
                ["SearchResultsContainer": [.body: 2]]
            )
        ]
    )
}
