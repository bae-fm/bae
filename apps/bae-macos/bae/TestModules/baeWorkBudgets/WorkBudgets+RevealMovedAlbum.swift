import BaeKitViews

extension WorkBudgets {
    static let revealMovedAlbumExceptions = exceptions(
        of: .revealMovedAlbum,
        [
            (
                "the grid draws as the reveal is asked for, as core places the card, as the rows at that place arrive and as the reveal ends",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            )
        ]
    )
}
