import BaeKitViews

extension WorkBudgets {
    static let typeSearchWithNoMatchesTurns = TurnException(
        interaction: .typeSearchWithNoMatches,
        turns: 4,
        reason:
            "the window lays out as each search answers and as the card measures its results"
    )
    static let typeSearchWithNoMatchesExceptions = exceptions(
        of: .typeSearchWithNoMatches,
        [
            (
                "each typed character starts a search, and the views draw again as each search answers",
                [
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacSearchCard": [.body: 2],
                    "MacSearchField": [.body: 3],
                    "MacSectionTabs": [.body: 2],
                    "MacTitleBar": [.body: 5],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            )
        ]
    )
}
