import BaeKitViews

extension WorkBudgets {
    static let showWelcomeOpenFailureDetailsExceptions = exceptions(
        of: .welcome(.showWelcomeOpenFailureDetails),
        [
            (
                "the Details button redraws for its pressed state and release",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
}
