extension WorkBudgets {
    static let heartAlbumOnIphoneExceptions = exceptions(
        of: .heartAlbumOnIphone,
        [
            (
                "The album's head and menu read the pending heart, and run again when the person chooses it, when the rating read answers and when the write ends.",
                [
                    "AlbumOptionsMenu": [.body: 3], "AlbumPageHead": [.body: 3],
                    "IosAlbumHeader": [.body: 3], "IosMoreMenu": [.body: 3],
                    "IosPageHead": [.body: 3],
                ]
            )
        ]
    )
}
