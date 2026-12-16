extension WorkBudgets {
    static let keepSourcePersonPictureTurns = TurnException(
        interaction: .keepSourcePersonPicture,
        turns: 6,
        reason:
            "The Keep answer changes the viewer’s button and adds the copied tile to the pictures sheet behind it."
    )
}
