extension WorkBudgets {
    static let findPersonToMergeExceptions = exceptions(
        of: .findPersonToMerge,
        [
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 2]]
            )
        ]
    )
}
