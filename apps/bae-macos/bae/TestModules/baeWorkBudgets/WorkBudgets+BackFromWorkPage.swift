import BaeKitViews

extension WorkBudgets {
    static let backFromWorkPageTurns = TurnException(
        interaction: .backFromWorkPage,
        turns: 9,
        reason:
            "the window lays out as the composer's page takes the work's place and as each of the page's reads and pictures answers"
    )

    static let backFromWorkPageExceptions = exceptions(
        of: .backFromWorkPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 8],
                ]
            ),
            (
                "the composer's page draws as it takes the work's place, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacPersonWorkRow": [.body: 4],
                    "PositionRows": [.body: 2],
                ]
            ),
            (
                "the page's buttons and menu draw again as the page takes its place",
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
