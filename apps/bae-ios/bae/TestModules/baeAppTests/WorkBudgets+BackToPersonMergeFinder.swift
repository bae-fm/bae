extension WorkBudgets {
    static let backToPersonMergeFinderTurns = TurnException(
        interaction: .backToPersonMergeFinder,
        turns: 4,
        reason:
            "The preview returns to the finder, which focuses its field and reopens the list read."
    )

    static let backToPersonMergeFinderExceptions = exceptions(
        of: .backToPersonMergeFinder,
        [
            (
                "The preview returns to the finder, which focuses its field and reopens the list read.",
                ["IosSheet": [.body: 2]]
            ),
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
