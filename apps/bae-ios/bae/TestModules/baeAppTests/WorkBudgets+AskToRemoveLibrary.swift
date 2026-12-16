import BaeKitViews

/// The window lays out in more turns than the default as the question about removing another library shows.
extension WorkBudgets {
    static let askToRemoveLibraryTurns = TurnException(
        interaction: .askToRemoveLibrary,
        turns: 6,
        reason:
            "the menu's closing, the count of what removing loses and the question's presentation lay the window out in turns of their own, and the fake hands the answers on"
    )

    /// Each view type over its default as the question about removing another library shows, by why.
    static let askToRemoveLibraryExceptions: [Exception] = exceptions(
        of: .askToRemoveLibrary,
        [
            (
                "the library's menu gives way to the steps that count unsent changes and returns when the question appears",
                [
                    "IosMoreMenu": [.body: 3]
                ]
            )
        ]
    )
}
