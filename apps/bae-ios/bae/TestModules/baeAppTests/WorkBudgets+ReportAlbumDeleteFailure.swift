extension WorkBudgets {
    static let reportAlbumDeleteFailureTurns = TurnException(
        interaction: .reportAlbumDeleteFailure,
        turns: 3,
        reason:
            "The confirmation closes over the album page, and the failed write adds a notice above the album header."
    )

    static let reportAlbumDeleteFailureExceptions = exceptions(
        of: .reportAlbumDeleteFailure,
        [
            (
                "The confirmation dismisses and the failed write inserts a notice under the bar.",
                [
                    "AlbumOptionsMenu": [.body: 2], "AlbumPage": [.body: 2],
                    "AlbumScreen": [.body: 2], "IosAlbumHeader": [.body: 2],
                    "IosDetailScreen": [.body: 2], "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 2], "IosPageHead": [.body: 2], "IosScreen": [.body: 2],
                ]
            ),
            (
                "The confirmation dismisses and the failure notice adds Retry and Details buttons to the page.",
                ["IosButton": [.body: 4]]
            ),
        ]
    )
}
