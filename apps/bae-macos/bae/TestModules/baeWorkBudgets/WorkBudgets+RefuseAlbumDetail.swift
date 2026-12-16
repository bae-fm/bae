import BaeKitViews

extension WorkBudgets {
    static let refuseAlbumDetailTurns = TurnException(
        interaction: .refuseAlbumDetail,
        turns: 3,
        reason:
            "The form lays out for the pending choice and again as the error restores the stored choice and presents the alert."
    )
    static let refuseAlbumDetailExceptions = exceptions(
        of: .refuseAlbumDetail,
        [
            (
                "The Detail row and both radio marks draw the pending choice and draw again when the refused write restores the stored choice.",
                [
                    "AlbumDetailChoice": [.body: 2],
                    "MacPictureChoice": [.body: 2],
                    "MacRadioMark": [.body: 4],
                ]
            )
        ]
    )
}
