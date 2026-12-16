extension WorkBudgets {
    static let searchAcrossSectionsExceptions = exceptions(
        of: .searchAcrossSections,
        [
            (
                "SearchResultsContainer starts its read and builds results when the read answers",
                ["SearchResultsContainer": [.body: 2]]
            )
        ]
    )
}
