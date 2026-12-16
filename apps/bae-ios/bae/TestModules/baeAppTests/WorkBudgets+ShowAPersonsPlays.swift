import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a person's plays show, by why.
    static let showAPersonsPlaysExceptions: [Exception] = exceptions(
        of: .showAPersonsPlays,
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
