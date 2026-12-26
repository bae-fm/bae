extension WorkBudgets {
    static let openPersonNameSourcesExceptions = exceptions(
        of: .openPersonNameSources,
        [
            (
                "The source field opens or closes its pop-up and updates the selected value or its source.",
                ["IosSourceField": [.body: 4]]
            )
        ]
    )
}
