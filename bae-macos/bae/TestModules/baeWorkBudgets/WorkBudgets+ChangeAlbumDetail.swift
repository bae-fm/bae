import BaeKitViews

extension WorkBudgets {
    static let changeAlbumDetailTurns = TurnException(
        interaction: .changeAlbumDetail,
        turns: 6,
        reason:
            "the window lays out the form in up to two turns for each of the selection, the write's return and the saved value"
    )
    static let changeAlbumDetailExceptions = exceptions(
        of: .changeAlbumDetail,
        [
            (
                "the choice and its radio marks draw the pending selection, then follow the stored configuration as the write returns and the read answers",
                [
                    "AlbumDetailChoice": [.body: 3],
                    "MacPictureChoice": [.body: 3],
                    "MacRadioMark": [.body: 6],
                ]
            )
        ]
    )
}
