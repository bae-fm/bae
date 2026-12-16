import BaeKitViews

/// The window lays out in more turns than the default as the removal of another library runs.
extension WorkBudgets {
    static let removeLibraryTurns = TurnException(
        interaction: .removeLibrary,
        turns: 6,
        reason:
            "the question's closing, the removal's steps on the row and the new listing lay the window out in turns of their own, and the fake hands the answers on"
    )

    /// Each view type over its default as the removal of another library runs, by why.
    static let removeLibraryExceptions: [Exception] = exceptions(
        of: .removeLibrary,
        [
            (
                "the row's menu gives way to removal progress, and the next listing omits the removed library",
                [
                    "IosMoreMenu": [.body: 5]
                ]
            )
        ]
    )
}
