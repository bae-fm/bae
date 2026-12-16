import BaeKitViews

extension WorkBudgets {
    static let typeWelcomeCodeTurns = TurnException(
        interaction: .typeWelcomeCode,
        turns: 3,
        reason:
            "the multiline field takes the keystrokes, the form groups the code, and the sheet enables Continue"
    )

    static let typeWelcomeCodeExceptions = exceptions(
        of: .typeWelcomeCode,
        [
            (
                "the sheet updates its controls when the form first receives the code",
                [
                    "MacButton": [.body: 3],
                    "MacSheetFooter": [.body: 2],
                ]
            ),
            (
                "the field takes the edited text, then draws the grouped code from the form",
                [
                    "BoxedField": [.body: 3],
                    "CodeField": [.body: 2],
                ]
            ),
        ]
    )
}
