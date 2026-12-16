extension WorkBudgets {
    static let addAlbumToQueueTurns = TurnException(
        interaction: .addAlbumToQueue,
        turns: 3,
        reason: "The menu closes and the queue answer inserts a confirmation banner."
    )
}
