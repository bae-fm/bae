extension WorkBudgets {
    static let rateAlbumOnIphoneTurns = TurnException(
        interaction: .rateAlbumOnIphone,
        turns: 3,
        reason: "The menu closes before the rating read updates the album header."
    )
}
