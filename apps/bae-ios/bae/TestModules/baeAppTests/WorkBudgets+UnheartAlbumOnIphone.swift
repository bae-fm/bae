extension WorkBudgets {
    static let unheartAlbumOnIphoneExceptions = exceptions(
        of: .unheartAlbumOnIphone,
        [
            (
                "The album's head and menu read the pending cleared heart, and run again when the person chooses it, when the rating read answers and when the write ends.",
                [
                    "AlbumOptionsMenu": [.body: 3], "AlbumPageHead": [.body: 3],
                    "IosAlbumHeader": [.body: 3], "IosMoreMenu": [.body: 3],
                    "IosPageHead": [.body: 3],
                ]
            )
        ]
    )
}
