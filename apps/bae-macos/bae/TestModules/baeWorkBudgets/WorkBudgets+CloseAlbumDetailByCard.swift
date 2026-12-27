extension WorkBudgets {
    static let closeAlbumDetailByCardTurns = TurnException(
        interaction: .albumDetail(.closeAlbumDetailByCard),
        turns: 3,
        reason:
            "the window lays out as the album stops being open, as the detail's spring runs and as the detail leaves the grid"
    )
}
