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
                "the sheet settles its presentation, and the standing read replaces the spinner with status rows",
                [
                    "IosList": [.body: 6],
                    "IosSection": [.body: 6],
                    "IosSheet": [.body: 6],
                ]
            )
        ]
    )
}
