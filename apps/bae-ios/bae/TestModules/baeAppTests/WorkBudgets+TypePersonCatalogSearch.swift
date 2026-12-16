extension WorkBudgets {
    static let typePersonCatalogSearchTurns = TurnException(
        interaction: .typePersonCatalogSearch,
        turns: 3,
        reason:
            "The name field edits its text, then the catalog answer replaces the rows and the sheet measures the new content."
    )

    static let typePersonCatalogSearchExceptions = exceptions(
        of: .typePersonCatalogSearch,
        [
            (
                "The name field edits its text, then the catalog answer replaces the rows and the sheet measures the new content.",
                [
                    "IosList": [.body: 3], "IosSection": [.body: 3], "IosSheet": [.body: 3],
                    "PersonLinkSheet": [.body: 2],
                ]
            )
        ]
    )
}
