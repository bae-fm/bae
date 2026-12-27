import BaeKitViews

extension WorkBudgets {

    static let typeWelcomeCodeExceptions = exceptions(
        of: .welcome(.typeWelcomeCode),
        [
            (
                "the field takes the edited text, then draws the grouped code from the form",
                [
                    "CodeField": [.body: 2]
                ]
            )
        ]
    )
}
