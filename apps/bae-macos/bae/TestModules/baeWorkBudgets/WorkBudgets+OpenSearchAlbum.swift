import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumTurns = TurnException(
        interaction: .openSearchAlbum,
        turns: 6,
        reason:
            "the window lays out as the card closes, the grid scrolls to the album and its detail opens"
    )
    static let openSearchAlbumExceptions = exceptions(
        of: .openSearchAlbum,
        [
            (
                "the grid draws as it scrolls the picked album into view and opens its detail",
                [
                    "MacAlbumGrid": [.body: 1]
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 3],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
