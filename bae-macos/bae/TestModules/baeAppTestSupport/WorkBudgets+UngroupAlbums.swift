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
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            )
        ]
    )
}
