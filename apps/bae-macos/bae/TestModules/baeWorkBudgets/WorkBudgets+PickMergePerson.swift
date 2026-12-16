import BaeKitViews

extension WorkBudgets {
    static let pickMergePersonTurns = TurnException(
        interaction: .pickMergePerson,
        turns: 4,
        reason:
            "the window lays out again in some runs, as the sheet's finder and the list behind it answer; two passes in the others"
    )

    static let pickMergePersonExceptions = exceptions(
        of: .pickMergePerson,
        [
            (
                "the views behind the sheet and the sheet itself run their bodies again in some runs, as the picked person's reads answer",
                [
                    "BrowseList": [.body: 2],
                    "MacLibraryRowButton": [.body: 3],
                    "MacPersonMerge": [.body: 2],
                    "MacSheet": [.body: 2],
                ]
            )
        ]
    )
}
