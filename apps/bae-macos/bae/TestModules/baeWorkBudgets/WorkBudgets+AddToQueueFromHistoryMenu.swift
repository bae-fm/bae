import BaeKitViews

extension WorkBudgets {
    static let addToQueueFromHistoryMenuTurns = TurnException(
        interaction: .history(.addToQueueFromHistoryMenu),
        turns: 2,
        reason:
            "The menu's panel lays out as it opens, and the queue button shows how many tracks the app added"
    )
}
