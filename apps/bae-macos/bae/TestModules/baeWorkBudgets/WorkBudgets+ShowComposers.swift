import BaeKitViews

extension WorkBudgets {
    static let showComposersTurns = TurnException(
        interaction: .showComposers,
        turns: 4,
        reason:
            "the window lays out as the view changes, and again as the new view's list and first page answer"
    )
    static let showComposersExceptions = exceptions(
        of: .showComposers,
        [
            (
                "The Library redraws as the composer list arrives.",
                [
                    "LibraryView": [.body: 2]
                ]
            )
        ]
    )
}
