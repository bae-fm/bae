import BaeKitViews

extension WorkBudgets {
    static let typeSearchWithNoMatchesExceptions = exceptions(
        of: .typeSearchWithNoMatches,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 2]
                ]
            ),
            (
                "the No matches card draws under the field",
                [
                    "MacSearchCard": [.body: 2]
                ]
            ),
        ]
    )
}
