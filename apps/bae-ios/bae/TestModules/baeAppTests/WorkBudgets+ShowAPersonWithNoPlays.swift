import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a person with no plays shows, by why.
    static let showAPersonWithNoPlaysExceptions: [Exception] = exceptions(
        of: .showAPersonWithNoPlays,
        [
            (
                "the screen runs again as its new list answers, and the pull-down that names whose plays it shows runs again with its name",
                [
                    "IosNavBar": [.body: 2],
                    "IosPullDownButton": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            )
        ]
    )
}
