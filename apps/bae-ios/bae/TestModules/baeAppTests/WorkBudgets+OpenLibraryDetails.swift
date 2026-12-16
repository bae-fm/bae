import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a library's details open, by why.
    static let openLibraryDetailsExceptions: [Exception] = exceptions(
        of: .openLibraryDetails,
        [
            (
                "the sheet settles its presentation, and the standing read replaces the spinner with status rows",
                [
                    "IosList": [.body: 2],
                    "IosSection": [.body: 2],
                    "IosSheet": [.body: 3],
                    "LibraryDetailsSheet": [.body: 5],
                ]
            )
        ]
    )
}
