import BaeKitViews

extension WorkBudgets {
    static let refuseAlbumDetailExceptions = exceptions(
        of: .settings(.refuseAlbumDetail),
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
