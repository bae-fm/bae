extension WorkBudgets {
    static let cancelPersonEditTurns = TurnException(
        interaction: .cancelPersonEdit,
        turns: 3,
        reason: "The editor dismisses its sheet and the underlying person page lays out again."
    )

    static let cancelPersonEditExceptions = exceptions(
        of: .cancelPersonEdit,
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 3], "IosSourceField": [.body: 9],
                    "IosTextField": [.body: 3],
                ]
            )
        ]
    )
}
