extension WorkBudgets {
    static let openPartFromPersonExceptions = exceptions(
        of: .openPartFromPerson,
        [
            (
                "The push and the parent work’s reads add the title and the rest of the work’s parts in separate turns.",
                [
                    "IosDetailScreen": [.body: 3], "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 4], "WorkPageContainer": [.body: 3],
                ]
            ),
            (
                "The push updates the mini player content attached to the source and destination screens.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
