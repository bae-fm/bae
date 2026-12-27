import BaeKitViews

extension WorkBudgets {
    static let restartTrackExceptions = exceptions(
        of: .playback(.restartTrack),
        [
            (
                "The icon style re-evaluates for its pressed state and for changes to its displayed glyph or tint.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 2]
                ]
            )
        ]
    )
}
