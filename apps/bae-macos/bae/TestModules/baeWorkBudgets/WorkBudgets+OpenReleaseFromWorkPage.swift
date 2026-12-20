import BaeKitViews

extension WorkBudgets {
    static let openReleaseFromWorkPageTurns = TurnException(
        interaction: .openReleaseFromWorkPage,
        turns: 7,
        reason:
            "the window lays out as the album's page takes the work's place in the grid and as each cover and read answers"
    )

    static let openReleaseFromWorkPageExceptions = exceptions(
        of: .openReleaseFromWorkPage,
        [
            (
                "the grid draws as it replaces the work's page and as it adds the album detail",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "each track column runs its body again once it knows which rows the scroll shows, and builds those",
                [
                    "VisibleTrackColumn": [.body: 2]
                ]
            ),
        ]
    )
}
