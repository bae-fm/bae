extension WorkBudgets {
    static let unheartAlbumOnIphoneExceptions = exceptions(
        of: .unheartAlbumOnIphone,
        [
            (
                "The album's head and menu draw the chosen cleared heart, then the read's old one when the write returns before the read answers, then the read's new one; each view that draws the heart runs once for each.",
                [
                    "IosAlbumMenu": [.body: 3], "IosAlbumMenuFace": [.body: 3],
                    "AlbumPageHead": [.body: 3], "AlbumPageHeadFace": [.body: 3],
                    "IosAlbumHeader": [.body: 3], "IosMoreMenu": [.body: 3],
                    "IosPageHead": [.body: 3],
                ]
            )
        ]
    )
}
