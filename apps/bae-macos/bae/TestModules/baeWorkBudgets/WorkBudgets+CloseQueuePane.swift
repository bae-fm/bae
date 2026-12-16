import BaeKitViews

extension WorkBudgets {
    static let closeQueuePaneTurns = TurnException(
        interaction: .closeQueuePane,
        turns: 3,
        reason:
            "The window widens the grid, removes the pane and updates the Queue button."
    )

    static let closeQueuePaneExceptions = exceptions(
        of: .closeQueuePane,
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
