extension WorkBudgets {
    static let backToPersonMergeFinderExceptions = exceptions(
        of: .backToPersonMergeFinder,
        [
            (
                "The finder creates its list while it waits and draws the results or the empty list when the count answers.",
                ["MergeCandidateRows": [.body: 2]]
            ),
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
