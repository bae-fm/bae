import BaeKitViews

extension WorkBudgets {
    static let switchAlbumDetailInRowTurns = TurnException(
        interaction: .switchAlbumDetailInRow,
        turns: 4,
        reason:
            "the window lays out after the selection, again when the other album's page is ready, and as the detail takes its height"
    )
    static let switchAlbumDetailInRowExceptions = exceptions(
        of: .switchAlbumDetailInRow,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 3]
                ]
            ),
            (
                "the grid draws as the other album opens, and again when its page is ready",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
        ]
    )
}
