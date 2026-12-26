extension WorkBudgets {
    static let openWorkFromAlbumDetailsExceptions = exceptions(
        of: .openWorkFromAlbumDetails,
        [
            (
                "The push creates the work page and the head and parts answers update its title and rows.",
                [
                    "WorkPageContent": [.body: 3], "IosNavBar": [.body: 4], "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )
}
