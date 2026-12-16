extension WorkBudgets {
    static let openPersonLinkSourcesExceptions = exceptions(
        of: .openPersonLinkSources,
        [
            (
                "The source field opens or closes its pop-up and updates the selected value or its source.",
                ["IosSourceField": [.body: 4]]
            )
        ]
    )
}
