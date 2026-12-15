import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumTurns = TurnException(
        interaction: .openSearchAlbum,
        turns: 26,
        reason:
            "the window lays out as the card closes, as the grid scrolls to the album and as the album's detail opens"
    )
    static let openSearchAlbumExceptions = exceptions(
        of: .openSearchAlbum,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the grid draws as the picked album opens, as it scrolls the card into view, and as its page is ready",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 3],
                    "MacSectionTabs": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
