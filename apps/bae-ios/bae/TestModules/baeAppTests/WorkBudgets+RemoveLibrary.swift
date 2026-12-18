import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the removal of another library runs, by why.
    static let removeLibraryExceptions: [Exception] = exceptions(
        of: .removeLibrary,
        [
            (
                "the row's menu gives way to removal progress, and the next listing omits the removed library",
                [
                    "IosMoreMenu": [.body: 5]
                ]
            ),
            (
                "the rows dim as the removal starts and return when it ends",
                ["LibraryActionAvailability": [.body: 4]]
            ),
        ]
    )
}
