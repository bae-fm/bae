extension WorkBudgets {
    static let typePersonCatalogSearchExceptions = exceptions(
        of: .typePersonCatalogSearch,
        [
            (
                "The name field edits its text, then the catalog answer replaces the rows, and the link sheet runs again with its sheet's frame.",
                [
                    "IosList": [.body: 3], "IosSection": [.body: 3], "IosSheet": [.body: 2],
                    "PersonLinkSheet": [.body: 2],
                ]
            )
        ]
    )
}
