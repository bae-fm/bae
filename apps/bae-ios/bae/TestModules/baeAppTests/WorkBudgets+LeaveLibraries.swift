import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as Libraries closes, by why.
    static let leaveLibrariesExceptions: [Exception] = exceptions(
        of: .leaveLibraries,
        [
            (
                "the library's screen runs again as the pop shows it and its list answers",
                [
                    "IosLibraryScreen": [.body: 2]
                ]
            )
        ]
    )
}
