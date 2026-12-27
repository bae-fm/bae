import BaeKitViews

extension WorkBudgets {
    static let openQueuePaneExceptions = exceptions(
        of: .queueAndPlaylists(.openQueuePane),
        [
            (
                "The icon style re-evaluates for its pressed state and for changes to its displayed glyph or tint.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 3]
                ]
            )
        ]
    )
}
