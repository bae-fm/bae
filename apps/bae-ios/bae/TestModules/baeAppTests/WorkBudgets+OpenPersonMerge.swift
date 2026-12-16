extension WorkBudgets {
    static let openPersonMergeTurns = TurnException(
        interaction: .openPersonMerge,
        turns: 5,
        reason:
            "The finder presents its sheet, focuses the field, and measures the list when its count answers."
    )

    static let openPersonMergeExceptions = exceptions(
        of: .openPersonMerge,
        [
            (
                "The finder presents its sheet, focuses the field, and measures the list when its count answers.",
                ["IosLibraryScreen": [.body: 2], "IosSheet": [.body: 2]]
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
