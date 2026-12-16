extension WorkBudgets {
    static let openPersonCatalogSearchTurns = TurnException(
        interaction: .openPersonCatalogSearch,
        turns: 4,
        reason:
            "The link sheet opens and measures its content again when the catalog search answers."
    )

    static let openPersonCatalogSearchExceptions = exceptions(
        of: .openPersonCatalogSearch,
        [
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 2], "IosSourceField": [.body: 6],
                    "IosTextField": [.body: 3],
                ]
            ),
            (
                "The link sheet opens and measures its content again when the catalog search answers.",
                ["IosSheet": [.body: 5], "PersonLinkSheet": [.body: 6]]
            ),
        ]
    )
}
