extension WorkBudgets {
    static let findPersonToMergeTurns = TurnException(
        interaction: .findPersonToMerge,
        turns: 3,
        reason:
            "The new query changes the finder’s count and rows and the sheet measures their height."
    )

    static let findPersonToMergeExceptions = exceptions(
        of: .findPersonToMerge,
        [
            (
                "The new query changes the finder’s count and rows and the sheet measures their height.",
                ["IosSheet": [.body: 2]]
            ),
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
