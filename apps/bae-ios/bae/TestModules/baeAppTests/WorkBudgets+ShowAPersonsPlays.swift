import BaeKitViews

/// The window lays out in more turns than the default as a person's plays show.
extension WorkBudgets {
    static let showAPersonsPlaysTurns = TurnException(
        interaction: .showAPersonsPlays,
        turns: 5,
        reason:
            "the menu's closing, the new list's count and its rows lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as a person's plays show, by why.
    static let showAPersonsPlaysExceptions: [Exception] = exceptions(
        of: .showAPersonsPlays,
        [
            (
                "the screen runs again as its new list answers, and the pull-down that names whose plays it shows runs again with its name",
                [
                    "IosHistory": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosPullDownButton": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            )
        ]
    )
}
