import BaeKitViews

extension WorkBudgets {

    static let typeWelcomeCodeExceptions = exceptions(
        of: .typeWelcomeCode,
        [
            (
                "the sheet updates its controls when the form first receives the code",
                [
                    "MacButton": [.body: 1],
                    "MacSheetFooter": [.body: 1],
                ]
            ),
            (
                "the field takes the edited text, then draws the grouped code from the form",
                [
                    "BoxedField": [.body: 2],
                    "CodeField": [.body: 2],
                ]
            ),
        ]
    )
}
