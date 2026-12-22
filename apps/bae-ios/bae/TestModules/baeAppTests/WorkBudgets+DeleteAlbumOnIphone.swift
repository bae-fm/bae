extension WorkBudgets {
    static let deleteAlbumOnIphoneExceptions = exceptions(
        of: .deleteAlbumOnIphone,
        [
            (
                "The confirmation dismisses and updates the album screen that presents it before the successful write closes the page.",
                [
                    "AlbumOptionsMenu": [.body: 2], "IosAlbumPageContent": [.body: 2],
                    "AlbumScreen": [.body: 2], "IosDetailScreen": [.body: 2],
                    "IosNavBar": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            )
        ]
    )
}
