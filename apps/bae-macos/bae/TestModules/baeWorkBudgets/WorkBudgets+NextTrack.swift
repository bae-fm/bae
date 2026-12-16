import BaeKitViews

extension WorkBudgets {
    static let nextTrackTurns = TurnException(
        interaction: .nextTrack,
        turns: 3,
        reason:
            "The transport accepts the press, then the track and its new position arrive in separate reads."
    )

    static let nextTrackExceptions = exceptions(
        of: .nextTrack,
        [
            (
                "The icon style re-evaluates for its pressed state and for changes to its displayed glyph or tint.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 2]
                ]
            ),
            (
                "The playing track changes before its new timeline arrives.",
                [
                    "PlaybackProgressView": [.body: 2]
                ]
            ),
        ]
    )
}
