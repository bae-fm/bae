import BaeKitViews

extension WorkBudgets {
    static let openSearchWorkTurns = TurnException(
        interaction: .search(.openSearchWork),
        turns: 4,
        reason:
            "the window lays out as the card closes, the page replaces the grid and the work's reads answer"
    )
    static let openSearchWorkExceptions = exceptions(
        of: .search(.openSearchWork),
        [
            (
                "the library draws as the work page opens and its reads answer",
                [
                    "LibraryView": [.body: 3],
                    "MacLibraryWork": [.body: 3],
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 3],
                ]
            ),
        ]
    )
}
