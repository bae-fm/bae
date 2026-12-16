extension WorkBudgets {
    static let closeAlbumTrackCreditsTurns = TurnException(
        interaction: .closeAlbumTrackCredits,
        turns: 3,
        reason: "The credits sheet dismisses and restores the album page’s layout."
    )
}
