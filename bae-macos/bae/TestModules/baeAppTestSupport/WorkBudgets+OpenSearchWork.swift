import BaeKitViews

extension WorkBudgets {
    static let openSearchWorkTurns = TurnException(
        interaction: .openSearchWork,
        turns: 43,
        reason:
            "the window lays out as the card closes, as the page takes the grid's place and as each of the page's reads and pictures answers"
    )
    static let openSearchWorkExceptions = exceptions(
        of: .openSearchWork,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the library draws as the page takes its place and as the page's reads answer",
                [
                    "LibraryView": [.body: 3]
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 4],
                    "MacSectionTabs": [.body: 5],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacWorkPage": [.body: 3]
                ]
            ),
        ]
    )
}
