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
                "The album's reads answer that the album is gone before the delete returns, so the screen and its bar draw the page without it before the page closes.",
                [
                    "AlbumScreen": [.body: 4],
                    "IosNavBar": [.body: 3],
                ]
            ),
        ]
    )
}
