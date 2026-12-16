import BaeKitViews

extension WorkBudgets {
    static let reverseAlbumSortTurns = TurnException(
        interaction: .reverseAlbumSort,
        turns: 6,
        reason:
            "The window lays out as the direction changes and as the replacement grid takes its count, rows and cover images."
    )
    static let reverseAlbumSortExceptions = exceptions(
        of: .reverseAlbumSort,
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
