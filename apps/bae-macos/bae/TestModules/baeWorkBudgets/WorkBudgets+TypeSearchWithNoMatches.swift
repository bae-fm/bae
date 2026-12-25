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
                "the card's container reads the live search and draws the No matches card under the field",
                [
                    "MacSearchCard": [.body: 2],
                    "MacSearchCardContainer": [.body: 2],
                ]
            ),
        ]
    )
}
