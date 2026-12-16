import BaeKitViews

extension WorkBudgets {
    static let backFromWorkPageTurns = TurnException(
        interaction: .backFromWorkPage,
        turns: 7,
        reason:
            "the window lays out as the composer's page takes the work's place and as each of its sections, rows and pictures answers"
    )

    static let backFromWorkPageExceptions = exceptions(
        of: .backFromWorkPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "the composer's page draws as it takes its place and as its sections and rows answer",
                [
                    "MacPersonPage": [.body: 5],
                    "MacPersonWorkRow": [.body: 2],
                ]
            ),
            (
                "the buttons for Back and the composer's menu draw as the page appears",
                [
                    "BoxedIconFace": [.body: 2]
                ]
            ),
        ]
    )
}
