extension WorkBudgets {
    static let setMainPersonPictureTurns = TurnException(
        interaction: .setMainPersonPicture,
        turns: 6,
        reason: "The viewer dismisses and the kept-pictures read moves the Main chip between tiles."
    )
}
