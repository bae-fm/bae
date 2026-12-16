extension WorkBudgets {
    static let clearAlbumRatingOnIphoneTurns = TurnException(
        interaction: .clearAlbumRatingOnIphone,
        turns: 3,
        reason: "The menu closes before the rating read removes the stars from the header."
    )
}
