import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the question about removing another library shows, by why.
    static let askToRemoveLibraryExceptions: [Exception] = exceptions(
        of: .askToRemoveLibrary,
        [
            (
                "the library's menu gives way to the steps that count unsent changes and returns when the question appears",
                [
                    "IosMoreMenu": [.body: 3]
                ]
            ),
            (
                "the rows dim as the count of unsent changes starts and return when it ends",
                ["LibraryActionAvailability": [.body: 4]]
            ),
        ]
    )
}
