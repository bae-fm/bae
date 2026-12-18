import BaeKitViews

extension WorkBudgets {
    static let ungroupAlbumsTurns = TurnException(
        interaction: .ungroupAlbums,
        turns: 5,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
    static let ungroupAlbumsExceptions = exceptions(
        of: .ungroupAlbums,
        [
            (
                "the albums view and the grid draw as the heading shows the person's choice and as the new list shows, and the grid again as it draws the new list in the old one's place",
                [
                    "LibraryAlbumsContent": [.body: 2],
                    "MacAlbumGrid": [.body: 3],
                ]
            )
        ]
    )
}
