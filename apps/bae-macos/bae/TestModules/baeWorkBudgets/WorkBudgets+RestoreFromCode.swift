import BaeKitViews

extension WorkBudgets {
    static let restoreFromCodeTurns = TurnException(
        interaction: .restoreFromCode,
        turns: 3,
        reason:
            "the sheet closes, the running restore takes the window, and the step core reports lays out"
    )

    static let restoreFromCodeExceptions = exceptions(
        of: .restoreFromCode,
        [
            (
                "The code's screen runs again as the code is read, as the restore starts and takes the window, and as core's connecting step adds Cancel and the two progress containers.",
                [
                    "MacProgressContainer": [.body: 4],
                    "MacWelcomeAddCode": [.body: 3],
                    "MacWelcomeAddCodeAdding": [.body: 3],
                ]
            )
        ]
    )
}
