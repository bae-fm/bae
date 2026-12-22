extension WorkBudgets {
    static let replaceSearchQueryExceptions = exceptions(
        of: .replaceSearchQuery,
        [
            (
                "IosSearchResults updates when the text changes and again when the read gives the replacement results.",
                ["IosSearchResults": [.body: 2]]
            )
        ]
    )
}
