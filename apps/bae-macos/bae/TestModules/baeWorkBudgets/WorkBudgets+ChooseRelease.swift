import BaeKitViews

extension WorkBudgets {

    static let chooseReleaseExceptions = exceptions(
        of: .chooseRelease,
        [
            (
                "these views run their bodies again at each step as the page changes to the other release",
                [
                    "Artwork": [.body: 1]
                ]
            )
        ]
    )
}
