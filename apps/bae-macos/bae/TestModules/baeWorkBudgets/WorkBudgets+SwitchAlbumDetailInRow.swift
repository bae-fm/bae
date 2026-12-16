import BaeKitViews

extension WorkBudgets {
    static let switchAlbumDetailInRowTurns = TurnException(
        interaction: .switchAlbumDetailInRow,
        turns: 5,
        reason:
            "The window lays out as the selection changes and as the new detail appears and takes its measured height."
    )
    static let switchAlbumDetailInRowExceptions = exceptions(
        of: .switchAlbumDetailInRow,
        [
            (
                "The artwork draws its placeholder and draws again after decoding the cover.",
                [
                    "Artwork": [.body: 3]
                ]
            ),
            (
                "The grid redraws as the selection changes, as the detail settles into its row and as the other album arrives.",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
        ]
    )
}
