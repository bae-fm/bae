extension WorkBudgets {
    static let openLackedAlbumExceptions = exceptions(
        of: .lackedPage(.openAlbum),
        [
            (
                "The push opens the page, and its read’s answer fills the bar’s title and the page.",
                [
                    "DetailReadContainer": [.body: 2], "IosDetailScreen": [.body: 2],
                    "IosNavBar": [.body: 2], "IosScreen": [.body: 2], "IosSwipeBack": [.body: 3],
                    "IosLackedPageScreen": [.body: 2],
                ]
            )
        ]
    )
}
