import BaeKitViews

extension WorkBudgets {
    static let reverseAlbumSortTurns = TurnException(
        interaction: .reverseAlbumSort,
        turns: 4,
        reason:
            "The window lays out as the direction changes and as the replacement grid takes its count, rows and cover images."
    )
    static let reverseAlbumSortExceptions = exceptions(
        of: .reverseAlbumSort,
        [
            (
                "the grid draws as the new list shows, and again as it draws the new list in the old one's place",
                ["MacAlbumGrid": [.body: 2]]
            )
        ]
    )
}
