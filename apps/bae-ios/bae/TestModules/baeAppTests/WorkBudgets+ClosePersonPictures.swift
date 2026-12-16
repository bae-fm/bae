extension WorkBudgets {
    static let closePersonPicturesTurns = TurnException(
        interaction: .closePersonPictures,
        turns: 3,
        reason: "Dismissing Pictures restores the editor under it."
    )
}
