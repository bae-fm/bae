import BaeKitViews

extension WorkBudgets {
    static let discardUnreadableInstallationTurns = TurnException(
        interaction: .welcomeCode(.discardUnreadableInstallation),
        turns: 4,
        reason:
            "the alert closes, the list is read again, then the next join's waiting step takes the window"
    )

    static let discardUnreadableInstallationExceptions = exceptions(
        of: .welcomeCode(.discardUnreadableInstallation),
        [
            (
                "the join that goes on takes the window, and its step changes as core says it waits for approval",
                [
                    "MacStep": [.body: 3],
                    "MacWelcomeAddCode": [.body: 2],
                    "MacWelcomeAddCodeRunning": [.body: 3],
                    "MacWelcomeJoinWaiting": [.body: 3],
                    "WelcomeView": [.body: 2],
                ]
            )
        ]
    )
}
