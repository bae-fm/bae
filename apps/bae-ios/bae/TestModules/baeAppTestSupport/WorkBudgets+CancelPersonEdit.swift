extension WorkBudgets {
    static let cancelPersonEditExceptions = exceptions(
        of: .cancelPersonEdit,
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSourceField": [.body: 9],
                    "IosTextField": [.body: 3],
                ]
            )
        ]
    )
}
