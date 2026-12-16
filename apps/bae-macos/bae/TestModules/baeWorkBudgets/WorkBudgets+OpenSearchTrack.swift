import BaeKitViews

extension WorkBudgets {
    static let openSearchTrackTurns = TurnException(
        interaction: .openSearchTrack,
        turns: 7,
        reason:
            "the window lays out as the card closes, the grid scrolls to the album and its detail reveals the track"
    )
    static let openSearchTrackExceptions = exceptions(
        of: .openSearchTrack,
        [
            (
                "the grid draws as it scrolls to the album and opens its detail at the track",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 3],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
