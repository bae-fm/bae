extension WorkBudgets {
    static let reportAlbumDeleteFailureExceptions = exceptions(
        of: .reportAlbumDeleteFailure,
        [
            (
                "The confirmation dismisses and the failed write inserts a notice under the bar.",
                [
                    "AlbumOptionsMenu": [.body: 2], "IosAlbumPageContent": [.body: 2],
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
