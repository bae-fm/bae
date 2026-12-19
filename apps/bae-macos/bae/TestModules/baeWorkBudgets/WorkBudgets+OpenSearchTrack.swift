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
                    "MacSearchField": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the album's detail builds no track row until its column knows which rows the scroll shows, then builds those, and the scroll to the track's row shows others",
                [
                    "VisibleTrackColumn": [.body: 6]
                ]
            ),
        ]
    )
}
