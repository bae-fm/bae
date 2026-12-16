import BaeKitViews

extension WorkBudgets {
    static let reorderQueuedEntryTurns = TurnException(
        interaction: .reorderQueuedEntry,
        turns: 5,
        reason:
            "The table shows the drop line and animates the move before the queue read supplies the stored order."
    )
}
