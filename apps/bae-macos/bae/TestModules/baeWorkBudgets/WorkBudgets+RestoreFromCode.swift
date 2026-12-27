import BaeKitViews

extension WorkBudgets {
    static let restoreFromCodeTurns = TurnException(
        interaction: .welcome(.restoreFromCode),
        turns: 3,
        reason:
            "the sheet closes, the running restore takes the window, and the step core reports lays out"
    )

    static let restoreFromCodeExceptions = exceptions(
        of: .welcome(.restoreFromCode),
        [
            (
                "The running restore's views run again as the restore starts and takes the window, and as core's connecting step adds Cancel and the two progress containers.",
                [
                    "MacProgressContainer": [.body: 4],
                    "MacWelcomeAddCodeAdding": [.body: 3],
                    "MacWelcomeAddCodeRunning": [.body: 3],
                ]
            )
        ]
    )
}
