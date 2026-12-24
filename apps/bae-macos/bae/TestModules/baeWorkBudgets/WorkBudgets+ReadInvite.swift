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
                "The code's screen runs again as the invite is read, then as core answers about a join under way.",
                [
                    "MacWelcomeAddCode": [.body: 2]
                ]
            ),
            (
                "The name step shows under the open sheet, runs again as the window becomes key, and again once the sheet has closed.",
                [
                    "BoxedField": [.body: 3],
                    "MacWelcomeJoinName": [.body: 3],
                ]
            ),
        ]
    )
}
