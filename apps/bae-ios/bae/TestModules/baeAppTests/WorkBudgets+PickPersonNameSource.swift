extension WorkBudgets {
    static let pickPersonNameSourceExceptions = exceptions(
        of: .pickPersonNameSource,
        [
            (
                "The source field opens or closes its pop-up and updates the selected value or its source.",
                ["IosSourceField": [.body: 4]]
            )
        ]
    )
}
