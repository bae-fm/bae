import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumTurns = TurnException(
        interaction: .deleteAlbum,
        turns: 5,
        reason:
            "The window lays out as the confirmation sheet closes and as the album list and its count change."
    )
    static let deleteAlbumExceptions = exceptions(
        of: .deleteAlbum,
        [
            (
                "The library redraws as the album leaves the list and as the replacement list answers.",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "The modal content redraws when the confirmation sheet changes.",
                [
                    "ModalHosted": [.body: 6]
                ]
            ),
        ]
    )
}
