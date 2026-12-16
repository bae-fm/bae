extension WorkBudgets {
    static let pickPersonCatalogRecordTurns = TurnException(
        interaction: .pickPersonCatalogRecord,
        turns: 5,
        reason:
            "The link sheet dismisses and the editor draws the linked record when the person head changes."
    )

    static let pickPersonCatalogRecordExceptions = exceptions(
        of: .pickPersonCatalogRecord,
        [
            (
                "The link sheet dismisses and the editor draws the linked record when the person head changes.",
                [
                    "IosLibraryRow": [.body: 2], "IosList": [.body: 2], "IosSection": [.body: 2],
                    "IosSheet": [.body: 3], "PersonLinkSheet": [.body: 2],
                ]
            ),
            (
                "Presenting or dismissing the sheet updates the editor’s field environment under it.",
                [
                    "IosSegmentedControl": [.body: 3], "IosSourceField": [.body: 9],
                    "IosTextField": [.body: 3],
                ]
            ),
        ]
    )
}
