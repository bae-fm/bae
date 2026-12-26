extension WorkBudgets {
    static let openPersonBioSourcesExceptions = exceptions(
        of: .openPersonBioSources,
        [
            (
                "The source field opens or closes its pop-up and updates the selected value or its source.",
                ["IosSourceField": [.body: 4]]
            )
        ]
    )
}
