import BaeKitViews

extension WorkBudgets {
    static let changeAlbumSortFieldTurns = TurnException(
        interaction: .changeAlbumSortField,
        turns: 6,
        reason:
            "The window lays out as the chooser opens and closes, as the sort changes and as the replacement list answers."
    )
    static let changeAlbumSortFieldExceptions = exceptions(
        of: .changeAlbumSortField,
        [
            (
                "the grid draws as the new list shows, and again as it draws the new list in the old one's place",
                ["MacAlbumGrid": [.body: 2]]
            )
        ]
    )
}
