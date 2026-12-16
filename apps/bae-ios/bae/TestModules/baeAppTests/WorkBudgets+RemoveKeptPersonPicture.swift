extension WorkBudgets {
    static let removeKeptPersonPictureTurns = TurnException(
        interaction: .removeKeptPersonPicture,
        turns: 6,
        reason: "The viewer dismisses and the kept-pictures read removes the tile from the sheet."
    )
}
