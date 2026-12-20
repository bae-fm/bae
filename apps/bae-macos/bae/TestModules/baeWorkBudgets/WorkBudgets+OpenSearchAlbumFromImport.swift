import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumFromImportTurns = TurnException(
        interaction: .openSearchAlbumFromImport,
        turns: 6,
        reason:
            "the window lays out as the card closes, the Library replaces Import and the album's detail opens"
    )
    static let openSearchAlbumFromImportExceptions = exceptions(
        of: .openSearchAlbumFromImport,
        [
            (
                "the grid draws when Library replaces Import and again as it opens the album's detail",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 3],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "each track column runs its body again once it knows which rows the scroll shows, and builds those",
                [
                    "VisibleTrackColumn": [.body: 2]
                ]
            ),
        ]
    )
}
