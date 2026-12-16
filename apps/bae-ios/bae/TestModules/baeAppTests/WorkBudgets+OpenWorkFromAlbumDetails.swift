extension WorkBudgets {
    static let openWorkFromAlbumDetailsTurns = TurnException(
        interaction: .openWorkFromAlbumDetails,
        turns: 5,
        reason:
            "The push and the work head and sections reads lay out the destination in separate turns."
    )

    static let openWorkFromAlbumDetailsExceptions = exceptions(
        of: .openWorkFromAlbumDetails,
        [
            (
                "The push creates the work page and the head and parts answers update its title and rows.",
                [
                    "IosDetailScreen": [.body: 4], "IosNavBar": [.body: 4], "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 4], "WorkPageContainer": [.body: 3],
                ]
            ),
            (
                "The push updates the mini player content attached to the destination.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
