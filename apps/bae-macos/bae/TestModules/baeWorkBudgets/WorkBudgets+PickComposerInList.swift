import BaeKitViews

extension WorkBudgets {
    static let pickComposerInListTurns = TurnException(
        interaction: .pickComposerInList,
        turns: 6,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio, sections and works each answer, and as the page takes the column's width"
    )

    static let pickComposerInListExceptions = exceptions(
        of: .pickComposerInList,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 1],
                    "MacIconButton": [.body: 1],
                    "MacMenuOpener": [.body: 1],
                ]
            ),
        ]
    )
}
