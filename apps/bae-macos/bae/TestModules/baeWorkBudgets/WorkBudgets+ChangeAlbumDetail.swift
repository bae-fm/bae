import BaeKitViews

extension WorkBudgets {
    static let changeAlbumDetailTurns = TurnException(
        interaction: .albumDetail(.changeAlbumDetail),
        turns: 3,
        reason:
            "The form lays out after the pending choice, the stored configuration and the end of the pending write."
    )
    static let changeAlbumDetailExceptions = exceptions(
        of: .albumDetail(.changeAlbumDetail),
        [
            (
                "The Detail row and both radio marks draw the pending choice, the stored configuration and the end of the pending write.",
                [
                    "AlbumDetailChoice": [.body: 3],
                    "MacPictureChoice": [.body: 3],
                    "MacRadioMark": [.body: 6],
                ]
            )
        ]
    )
}
