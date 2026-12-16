extension WorkBudgets {
    static let playAlbumNextTurns = TurnException(
        interaction: .playAlbumNext,
        turns: 3,
        reason: "The menu closes and the queue answer inserts a confirmation banner."
    )
}
