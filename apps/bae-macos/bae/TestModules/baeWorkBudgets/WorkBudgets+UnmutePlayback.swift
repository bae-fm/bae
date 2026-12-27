import BaeKitViews

extension WorkBudgets {
    static let unmutePlaybackExceptions = exceptions(
        of: .playback(.unmutePlayback),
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
