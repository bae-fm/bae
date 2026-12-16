import BaeKitViews

extension WorkBudgets {
    static let goToNowPlayingFromQueueTurns = TurnException(
        interaction: .goToNowPlayingFromQueue,
        turns: 6,
        reason:
            "The grid scrolls to the album, lays out its detail and reveals the playing row."
    )

    static let goToNowPlayingFromQueueExceptions = exceptions(
        of: .goToNowPlayingFromQueue,
        [
            (
                "The grid updates its reveal as the album position, detail height and track position become available.",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            )
        ]
    )
}
