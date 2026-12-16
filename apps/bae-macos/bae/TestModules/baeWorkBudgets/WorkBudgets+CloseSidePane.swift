import BaeKitViews

extension WorkBudgets {
    static let closeSidePaneTurns = TurnException(
        interaction: .closeSidePane,
        turns: 3,
        reason:
            "The window widens the grid as it removes the side pane and updates the Queue button."
    )
}
