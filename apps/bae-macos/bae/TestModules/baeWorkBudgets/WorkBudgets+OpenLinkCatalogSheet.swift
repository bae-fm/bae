import BaeKitViews

extension WorkBudgets {
    static let openLinkCatalogSheetTurns = TurnException(
        interaction: .personSheet(.openLinkCatalogSheet),
        turns: 3,
        reason:
            "the window lays out again at each step as the Link sheet opens over the editor and the catalog's artists answer"
    )

    static let openLinkCatalogSheetExceptions = exceptions(
        of: .personSheet(.openLinkCatalogSheet),
        [
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "FieldColumn": [.body: 2],
                    "MacButton": [.body: 3],
                    "MacLibraryPersonLink": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 2],
                    "PersonLinkSubmit": [.body: 2],
                ]
            )
        ]
    )
}
