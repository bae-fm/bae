extension WorkBudgets {
    static let searchAcrossSectionsExceptions = exceptions(
        of: .searchAcrossSections,
        [
            (
                "IosSearchResults starts its read and builds results when the read answers",
                ["IosSearchResults": [.body: 2]]
            )
        ]
    )
}
