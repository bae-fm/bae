extension WorkBudgets {
    static let searchWithNoMatchesExceptions = exceptions(
        of: .searchWithNoMatches,
        [
            (
                "IosSearchResults starts its read and builds results when the read answers",
                ["IosSearchResults": [.body: 2]]
            )
        ]
    )
}
