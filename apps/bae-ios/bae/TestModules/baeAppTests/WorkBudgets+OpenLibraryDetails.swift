import BaeKitViews

/// The window lays out in more turns than the default as a library's details open.
extension WorkBudgets {
    static let openLibraryDetailsTurns = TurnException(
        interaction: .openLibraryDetails,
        turns: 6,
        reason:
            "the menu's closing, the sheet's presentation and the answer of the standing read lay the window out in turns of their own, and the fake hands the answer on"
    )

    /// Each view type over its default as a library's details open, by why.
    static let openLibraryDetailsExceptions: [Exception] = exceptions(
        of: .openLibraryDetails,
        [
            (
                "the sheet runs its body as it is made, when its environment settles and when the standing read answers, which replaces its spinner with the status rows; its list runs again with it",
                [
                    "IosList": [.body: 6],
                    "IosRow": [.body: 24],
                    "IosSection": [.body: 6],
                    "IosSpinner": [.body: 4],
                    "IosSheet": [.body: 6],
                    "LibraryDetailsSheet": [.body: 6],
                ]
            )
        ]
    )
}
