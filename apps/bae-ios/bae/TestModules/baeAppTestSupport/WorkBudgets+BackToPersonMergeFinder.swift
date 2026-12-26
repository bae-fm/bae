extension WorkBudgets {
    static let backToPersonMergeFinderExceptions = exceptions(
        of: .backToPersonMergeFinder,
        [
            (
                "The finder creates its list while it waits and draws the results or the empty list when the count answers.",
                ["MergeCandidateRows": [.body: 2]]
            ),
            (
                "The finder's results run before their task opens the search and again when the list answers.",
                ["MergeSearchResults": [.body: 2]]
            ),
        ]
    )
}
