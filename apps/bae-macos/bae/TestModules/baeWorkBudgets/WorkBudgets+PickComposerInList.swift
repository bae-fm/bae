import BaeKitViews

extension WorkBudgets {
    static let pickComposerInListTurns = TurnException(
        interaction: .pickComposerInList,
        turns: 8,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio, sections and works each answer, and as the page takes the column's width"
    )

    static let pickComposerInListExceptions = exceptions(
        of: .pickComposerInList,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacPersonWorkRow": [.body: 2],
                    "PositionRows": [.body: 2],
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
                    "MacButton": [.body: 2],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                ]
            ),
        ]
    )
}
