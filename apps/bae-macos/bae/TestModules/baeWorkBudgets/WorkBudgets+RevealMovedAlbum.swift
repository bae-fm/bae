import BaeKitViews

extension WorkBudgets {
    static let revealMovedAlbumExceptions = exceptions(
        of: .revealMovedAlbum,
        [
            (
                "the list answers the reveal in three windows of rows, each of which changes where the grid finds the open card and the card on top, and the grid draws for each and once more as it keeps the card on top",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            )
        ]
    )
}
