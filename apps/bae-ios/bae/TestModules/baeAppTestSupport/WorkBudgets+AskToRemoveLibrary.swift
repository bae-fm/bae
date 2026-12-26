import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the question about removing another library shows, by why.
    static let askToRemoveLibraryExceptions: [Exception] = exceptions(
        of: .askToRemoveLibrary,
        [
            (
                "the rows dim as the count of unsent changes starts and return when it ends",
                ["LibraryActionAvailability": [.body: 4]]
            )
        ]
    )
}
