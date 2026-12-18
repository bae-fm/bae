import BaeKitViews

extension WorkBudgets {

    static let typeWelcomeCodeExceptions = exceptions(
        of: .typeWelcomeCode,
        [
            (
                "the field takes the edited text, then draws the grouped code from the form",
                [
                    "BoxedField": [.body: 2],
                    "CodeField": [.body: 2],
                ]
            )
        ]
    )
}
