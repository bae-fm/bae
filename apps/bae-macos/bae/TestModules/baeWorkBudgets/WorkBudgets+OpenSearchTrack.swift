import BaeKitViews

extension WorkBudgets {
    static let openSearchTrackTurns = TurnException(
        interaction: .openSearchTrack,
        turns: 6,
        reason:
            "the window lays out as the card closes, the grid scrolls to the album and its detail reveals the track"
    )
    static let openSearchTrackExceptions = exceptions(
        of: .openSearchTrack,
        [
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the grid runs its body again when the album's page reaches the detail's slot",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
        ]
    )
}
