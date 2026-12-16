import BaeKitViews

/// The exceptions to the default budgets as a part's page opens from its
/// work's page.
extension WorkBudgets {
    /// Each view type over its default as the part's page opens, by why.
    static let openWorkPartExceptions: [Exception] = exceptions(
        of: .openWorkPart,
        [
            (
                "the push and the first work-page answer update the screen and its bar",
                [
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
