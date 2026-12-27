import BaeKitViews

extension WorkBudgets {
    static let previousTrackExceptions = exceptions(
        of: .playback(.previousTrack),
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
