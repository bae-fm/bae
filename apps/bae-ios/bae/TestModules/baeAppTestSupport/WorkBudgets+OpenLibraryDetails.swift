import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a library's details open, by why.
    static let openLibraryDetailsExceptions: [Exception] = exceptions(
        of: .openLibraryDetails,
        [
            (
                "the standing read supplies the status rows",
                [
                    "LibraryStandingRows": [.body: 2]
                ]
            )
        ]
    )
}
