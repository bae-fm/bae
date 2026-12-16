import BaeKitViews

/// The exceptions to the default budgets as a part's page opens from its
/// work's page.
extension WorkBudgets {
    static let openWorkPartTurns = TurnException(
        interaction: .openWorkPart,
        turns: 5,
        reason:
            "the tap's push, the answers of the part page's five reads and the covers' decodes lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as the part's page opens, by why.
    static let openWorkPartExceptions: [Exception] = exceptions(
        of: .openWorkPart,
        [
            (
                "the page's container runs as it is made and again as each of the reads of the work's head, parts, releases, recordings and sizes answers; its screen and the bar run again with the push and the page's first read",
                [
                    "WorkPageContainer": [.body: 3],
                    "IosDetailScreen": [.body: 3],
                    "IosScreen": [.body: 3],
                    "IosNavBar": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes",
                ["Artwork": [.body: 4]]
            ),
        ]
    )
}
