extension WorkBudgets {
    static let cancelPersonMergeTurns = TurnException(
        interaction: .cancelPersonMerge,
        turns: 4,
        reason:
            "The finder dismisses and releases the keyboard, restoring the layout of the person page."
    )
}
