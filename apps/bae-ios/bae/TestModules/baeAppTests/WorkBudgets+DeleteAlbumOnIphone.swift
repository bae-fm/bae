extension WorkBudgets {
    static let deleteAlbumOnIphoneExceptions = exceptions(
        of: .deleteAlbumOnIphone,
        [
            (
                "The confirmation dismisses and updates the album screen that presents it before the successful write closes the page.",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumPageContent": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            ),
            (
                "Closing the page changes its screen's dismiss action, so the screen and its bar draw the album once more as the page leaves.",
                [
                    "AlbumScreen": [.body: 2],
                    "IosNavBar": [.body: 2],
                ]
            ),
        ]
    )
}
