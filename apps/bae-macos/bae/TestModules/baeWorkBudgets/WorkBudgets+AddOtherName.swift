import BaeKitViews

extension WorkBudgets {

    static let addOtherNameExceptions = exceptions(
        of: .addOtherName,
        [
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "BoxedField": [.body: 3]
                ]
            )
        ]
    )
}
