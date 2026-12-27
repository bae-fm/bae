import BaeKitViews

extension WorkBudgets {
    static let playNextFromHistoryMenuTurns = TurnException(
        interaction: .history(.playNextFromHistoryMenu),
        turns: 2,
        reason:
            "The menu's panel lays out as it opens, and the queue button shows how many tracks the app added"
    )
}
