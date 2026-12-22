import BaeKitViews

extension WorkBudgets {
    static let joinLibraryTurns = TurnException(
        interaction: .joinLibrary,
        turns: 6,
        reason:
            "the waiting step takes the name step's place, then each state core reports for the join lays out"
    )

    static let joinLibraryExceptions = exceptions(
        of: .joinLibrary,
        [
            (
                "The join's screens run again as the join starts, then as each state core reports for it arrives.",
                [
                    "BoxedField": [.body: 2],
                    "MacWelcomeAddCode": [.body: 3],
                    "MacWelcomeJoinWaiting": [.body: 3],
                    "MacStep": [.body: 3],
                ]
            )
        ]
    )
}
