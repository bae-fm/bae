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
                "The confirmation dismisses and updates the bar that carries it, then the closing page changes the dismiss action that the bar's back button calls.",
                ["IosNavBar": [.body: 2]]
            ),
        ]
    )
}
