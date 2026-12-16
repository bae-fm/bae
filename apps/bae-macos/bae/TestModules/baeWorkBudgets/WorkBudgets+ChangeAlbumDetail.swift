import BaeKitViews

extension WorkBudgets {
    static let changeAlbumDetailTurns = TurnException(
        interaction: .changeAlbumDetail,
        turns: 6,
        reason:
            "The form lays out after the pending choice, the stored configuration and the end of the pending write."
    )
    static let changeAlbumDetailExceptions = exceptions(
        of: .changeAlbumDetail,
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
