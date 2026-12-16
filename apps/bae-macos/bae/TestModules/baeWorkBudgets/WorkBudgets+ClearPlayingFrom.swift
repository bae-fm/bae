extension WorkBudgets {
    static let clearPlayingFromTurns = TurnException(
        interaction: .clearPlayingFrom,
        turns: 4,
        reason:
            "The Clear button shows its press and release, then the queue removes the context heading and rows."
    )
}
