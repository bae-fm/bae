import BaeKitViews

extension WorkBudgets {
    static let openSearchComposerTurns = TurnException(
        interaction: .search(.openSearchComposer),
        turns: 7,
        reason:
            "the window lays out as the card closes, the page replaces the grid and the person's reads answer"
    )
    static let openSearchComposerExceptions = exceptions(
        of: .search(.openSearchComposer),
        [
            (
                "the page draws as its header, links and works arrive and as it arranges the work rows",
                [
                    "Artwork": [.body: 5],
                    "MacPersonPage": [.body: 5],
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 3],
                ]
            ),
            rowsTakeTheirIds,
        ]
    )
}
