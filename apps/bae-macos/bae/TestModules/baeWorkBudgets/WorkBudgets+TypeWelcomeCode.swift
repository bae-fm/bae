import BaeKitViews

extension WorkBudgets {
    static let typeWelcomeCodeTurns = TurnException(
        interaction: .typeWelcomeCode,
        turns: 10,
        reason:
            "each of the five keys updates the multiline field and the code form, which lays out the sheet again"
    )

    static let typeWelcomeCodeExceptions = exceptions(
        of: .typeWelcomeCode,
        [
            (
                "each key updates the form's code, which the code screen, its sheet and the field read",
                [
                    "CodeEntryScreen": [.body: 5],
                    "CodeField": [.body: 5],
                    "EnterCodeSheet": [.body: 5],
                ]
            ),
            (
                "each key updates the editor and its boxed field as the form takes the edited text",
                [
                    "BoxedField": [.body: 10]
                ]
            ),
        ]
    )
}
