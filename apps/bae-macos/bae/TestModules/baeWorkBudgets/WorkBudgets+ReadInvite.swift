import BaeKitViews

extension WorkBudgets {
    static let readInviteTurns = TurnException(
        interaction: .readInvite,
        turns: 3,
        reason:
            "the sheet closes, the name step takes the window, and its field takes the keyboard"
    )

    static let readInviteExceptions = exceptions(
        of: .readInvite,
        [
            (
                "The code's screen runs again as the invite is read, then as core answers about a join under way, and the name field takes the keyboard.",
                [
                    "BoxedField": [.body: 2],
                    "MacWelcomeAddCode": [.body: 2],
                    "MacWelcomeJoinName": [.body: 2],
                ]
            )
        ]
    )
}
