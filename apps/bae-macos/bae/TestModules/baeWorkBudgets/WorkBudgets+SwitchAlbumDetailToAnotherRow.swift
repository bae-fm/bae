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
                "The grid redraws as the selection changes, as the detail settles into its row and as the other album arrives.",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
            (
                "each track column runs its body again once it knows which rows the scroll shows, and builds those",
                [
                    "VisibleTrackColumn": [.body: 3]
                ]
            ),
        ]
    )
}
