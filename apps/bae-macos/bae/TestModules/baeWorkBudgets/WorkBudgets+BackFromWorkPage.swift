import BaeKitViews

extension WorkBudgets {
    static let backFromWorkPageTurns = TurnException(
        interaction: .backFromWorkPage,
        turns: 8,
        reason:
            "the window lays out as the composer's page takes the work's place and as each of its sections, rows and pictures answers"
    )

    static let backFromWorkPageExceptions = exceptions(
        of: .backFromWorkPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6],
                ]
            ),
            (
                "the composer's page draws as it takes its place and as its sections and rows answer",
                [
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacPersonWorkRow": [.body: 4],
                    "PositionRows": [.body: 2],
                ]
            ),
            (
                "the page's more menu and its button draw again as the page takes its place",
                [
                    "BoxedIconFace": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                ]
            ),
        ]
    )
}
