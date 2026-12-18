import BaeKitViews

extension WorkBudgets {
    static let typeSearchWithNoMatchesTurns = TurnException(
        interaction: .typeSearchWithNoMatches,
        turns: 4,
        reason:
            "the window lays out for the typed text and the No matches card"
    )
    static let typeSearchWithNoMatchesExceptions = exceptions(
        of: .typeSearchWithNoMatches,
        [
            (
                "the search field and title bar draw for the text, the result and the open card",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the window draws the No matches card and places it under the field",
                [
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacSearchCard": [.body: 2],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            ),
        ]
    )
}
