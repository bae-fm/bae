import BaeKitViews

extension WorkBudgets {
    static let pickComposerInListTurns = TurnException(
        interaction: .personAndWorkPages(.pickComposerInList),
        turns: 5,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio, sections and works each answer, and as the page takes the column's width"
    )

    static let pickComposerInListExceptions = exceptions(
        of: .personAndWorkPages(.pickComposerInList),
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
            rowsTakeTheirIds,
        ]
    )
}
