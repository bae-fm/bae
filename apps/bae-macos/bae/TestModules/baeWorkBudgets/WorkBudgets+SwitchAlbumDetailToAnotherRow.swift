import BaeKitViews

extension WorkBudgets {
    static let switchAlbumDetailToAnotherRowTurns = TurnException(
        interaction: .switchAlbumDetailToAnotherRow,
        turns: 6,
        reason:
            "The window lays out as the selection changes and as the new detail appears and takes its measured height."
    )
    static let switchAlbumDetailToAnotherRowExceptions = exceptions(
        of: .switchAlbumDetailToAnotherRow,
        [
            (
                "The grid redraws as the selection changes, as the list's window marks the new card, as the detail settles into its row and as the other album arrives.",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            )
        ]
    )
}
