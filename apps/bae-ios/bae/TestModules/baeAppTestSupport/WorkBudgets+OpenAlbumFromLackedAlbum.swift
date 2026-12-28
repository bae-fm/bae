extension WorkBudgets {
    static let openAlbumFromLackedAlbumExceptions = exceptions(
        of: .lackedPage(.openHeldAlbum),
        [
            (
                "The push opens the album page and the album and storage reads fill its header and tracks.",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumMenuFace": [.body: 2],
                    "IosAlbumPageContent": [.body: 2],
                    "AlbumScreen": [.body: 4], "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 2], "IosNavBar": [.body: 5],
                    "IosScreen": [.body: 3], "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2]]
            ),
        ]
    )
}
