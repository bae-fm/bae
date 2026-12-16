import BaeKitViews

extension WorkBudgets {
    static let openQueuePaneTurns = TurnException(
        interaction: .openQueuePane,
        turns: 3,
        reason:
            "The grid narrows before the pane mounts. The new pane lays out its content and measures its tabs."
    )

    static let openQueuePaneExceptions = exceptions(
        of: .openQueuePane,
        [
            (
                "The icon style re-evaluates for its pressed state and for changes to its displayed glyph or tint.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 3]
                ]
            ),
            (
                "The segments re-evaluate with their measured frames for accessibility.",
                [
                    "MacSegmentedControl": [.body: 2]
                ]
            ),
        ]
    )
}
