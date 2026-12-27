import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumFromImportTurns = TurnException(
        interaction: .search(.openSearchAlbumFromImport),
        turns: 6,
        reason:
            "the window lays out as the card closes, the Library replaces Import and the album's detail opens"
    )
    static let openSearchAlbumFromImportExceptions = exceptions(
        of: .search(.openSearchAlbumFromImport),
        [
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 4],
                ]
            )
        ]
    )
}
