import BaeKitViews

extension WorkBudgets {
    static let mutePlaybackExceptions = exceptions(
        of: .playback(.mutePlayback),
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
