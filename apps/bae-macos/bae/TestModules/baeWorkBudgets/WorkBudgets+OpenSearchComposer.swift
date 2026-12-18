import BaeKitViews

extension WorkBudgets {
    static let openSearchComposerTurns = TurnException(
        interaction: .openSearchComposer,
        turns: 7,
        reason:
            "the window lays out as the card closes, the page replaces the grid and the person's reads answer"
    )
    static let openSearchComposerExceptions = exceptions(
        of: .openSearchComposer,
        [
            (
                "the page draws as its header, links and works arrive and as it arranges the work rows",
                [
                    "Artwork": [.body: 5],
                    "MacButton": [.body: 1],
                    "MacIconButton": [.body: 5],
                    "MacMenuOpener": [.body: 1],
                    "MacPersonPage": [.body: 5],
                    "MacSiteLinks": [.body: 1],
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
