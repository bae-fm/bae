import BaeKitViews

extension WorkBudgets {
    static let restoreSavedCodeTurns = TurnException(
        interaction: .welcome(.restoreSavedCode),
        turns: 3,
        reason:
            "the step shows its progress, then the state core reports for the restore lays out"
    )

    static let restoreSavedCodeExceptions = exceptions(
        of: .welcome(.restoreSavedCode),
        [
            (
                "The step and its primary button run again as the restore starts and as core reports its state.",
                [
                    "BootstrapCodeView": [.body: 2],
                    "MacButton": [.body: 2],
                ]
            )
        ]
    )
}
