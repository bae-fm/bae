import BaeKitViews

extension WorkBudgets {
    static let showUpcomingFailureDetailsExceptions = exceptions(
        of: .showUpcomingFailureDetails,
        [
            (
                "Details' face draws at the press and again at the release.",
                ["MacBorderlessButtonStyle.Face": [.body: 2]]
            )
        ]
    )
}
