extension WorkBudgets {
    static let reportAlbumDeleteFailureExceptions = exceptions(
        of: .albumDelete(.reportFailure),
        [
            (
                "The confirmation dismisses and the failed write inserts a notice under the bar.",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumPageContent": [.body: 2],
                    "AlbumScreen": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosNavBar": [.body: 2], "IosScreen": [.body: 2],
                ]
            ),
            (
                "The confirmation dismisses and the failure notice adds Retry and Details buttons to the page.",
                ["IosButton": [.body: 4]]
            ),
        ]
    )
}
