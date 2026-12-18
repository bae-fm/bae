import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumTurns = TurnException(
        interaction: .deleteAlbum,
        turns: 5,
        reason:
            "The window lays out as the confirmation sheet closes and as the album list and its count change; repeats lay out in 4 or 5 turns."
    )
    static let deleteAlbumExceptions = exceptions(
        of: .deleteAlbum,
        [
            (
                "The library redraws as the album leaves the list and as the replacement list answers.",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            )
        ]
    )
}
