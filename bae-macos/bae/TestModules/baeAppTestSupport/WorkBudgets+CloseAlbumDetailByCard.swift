import BaeKitViews

extension WorkBudgets {
    static let closeAlbumDetailByCardTurns = TurnException(
        interaction: .closeAlbumDetailByCard,
        turns: 4,
        reason:
            "the window lays out as the album stops being open, as the detail's spring runs and as the detail leaves the grid"
    )
    static let closeAlbumDetailByCardExceptions = exceptions(
        of: .closeAlbumDetailByCard,
        [
            (
                "the grid draws as the album stops being open, and again as the closing spring ends and the detail leaves it",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            )
        ]
    )
}
