import BaeKitViews

extension WorkBudgets {
    static let openLinkCatalogSheetTurns = TurnException(
        interaction: .openLinkCatalogSheet,
        turns: 4,
        reason:
            "the window lays out again at each step as the Link sheet opens over the editor and the catalog's artists answer"
    )

    static let openLinkCatalogSheetExceptions = exceptions(
        of: .openLinkCatalogSheet,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacMenuOpener": [.body: 6],
                    "MacPopUpButton": [.body: 12],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 3],
                    "MacSourceField": [.body: 12],
                    "PrimaryButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "BoxedField": [.body: 3],
                    "FieldColumn": [.body: 2],
                    "MacLinkCatalogSheet": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 2],
                ]
            ),
        ]
    )
}
