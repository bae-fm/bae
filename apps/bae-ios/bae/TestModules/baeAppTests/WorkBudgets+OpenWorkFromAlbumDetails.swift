extension WorkBudgets {
    static let openWorkFromAlbumDetailsExceptions = exceptions(
        of: .openWorkFromAlbumDetails,
        [
            (
                "The push creates the work page and the head and parts answers update its title and rows.",
                [
                    "IosDetailScreen": [.body: 4], "IosNavBar": [.body: 4], "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 4],
                ]
            ),
            (
                "The push updates the mini player content attached to the destination.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
