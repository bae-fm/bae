import BaeKitViews

extension WorkBudgets {
    static let joinLibraryTurns = TurnException(
        interaction: .welcome(.joinLibrary),
        turns: 6,
        reason:
            "the waiting step takes the name step's place, then each state core reports for the join lays out"
    )

    static let joinLibraryExceptions = exceptions(
        of: .welcome(.joinLibrary),
        [
            (
                "The join's screens run again as the join starts, then as each state core reports for it arrives.",
                [
                    "MacWelcomeAddCodeRunning": [.body: 3],
                    "MacWelcomeJoinWaiting": [.body: 3],
                    "MacStep": [.body: 3],
                ]
            )
        ]
    )

    static let joinLeavingNoJoinUnderWayTurns = TurnException(
        interaction: .welcome(.joinLeavingNoJoinUnderWay),
        turns: 3,
        reason:
            "the waiting step takes the name step's place, then the name step comes back with the error"
    )

    static let joinLeavingNoJoinUnderWayExceptions = exceptions(
        of: .welcome(.joinLeavingNoJoinUnderWay),
        [
            (
                "The screen takes the waiting step, which runs as the join starts, as bae begins to follow it, as it ends and as the error arrives, then goes back to the name step with the error.",
                [
                    "MacWelcomeAddCode": [.body: 2],
                    "MacWelcomeAddCodeRunning": [.body: 4],
                    "MacWelcomeJoinWaiting": [.body: 4],
                    "MacStep": [.body: 5],
                ]
            )
        ]
    )
}
