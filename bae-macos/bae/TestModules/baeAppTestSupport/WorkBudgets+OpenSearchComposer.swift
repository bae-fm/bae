import BaeKitViews

extension WorkBudgets {
    static let openSearchComposerTurns = TurnException(
        interaction: .openSearchComposer,
        turns: 41,
        reason:
            "the window lays out as the card closes, as the page takes the grid's place and as each of the page's reads and pictures answers"
    )
    static let openSearchComposerExceptions = exceptions(
        of: .openSearchComposer,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 5]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 8],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 4],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                    "PositionRows": [.body: 2],
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 4],
                    "MacSectionTabs": [.body: 5],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the window's content draws again as the card closes and the keyboard leaves the search field",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
        ]
    )
}
