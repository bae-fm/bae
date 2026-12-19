import BaeKitViews

extension WorkBudgets {
    static let toggleQueueFromViewMenuTurns = TurnException(
        interaction: .toggleQueueFromViewMenu,
        turns: 3,
        reason:
            "the side pane opens beside the albums, and the grid and the pane each lay out at the new width"
    )
}
