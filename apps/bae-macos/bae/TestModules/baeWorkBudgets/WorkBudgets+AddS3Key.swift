import BaeKitViews

extension WorkBudgets {
    static let addS3KeyTurns = TurnException(
        interaction: .welcome(.addS3Key),
        turns: 3,
        reason:
            "the sheet closes, the running restore takes the window, and the step core reports lays out"
    )

    static let addS3KeyExceptions = exceptions(
        of: .welcome(.addS3Key),
        [
            (
                "The running restore's views run again as the key sheet closes, the restore takes the window and core reports its step.",
                [
                    "MacWelcomeAddCodeAdding": [.body: 2],
                    "MacWelcomeAddCodeRunning": [.body: 2],
                ]
            )
        ]
    )
}
