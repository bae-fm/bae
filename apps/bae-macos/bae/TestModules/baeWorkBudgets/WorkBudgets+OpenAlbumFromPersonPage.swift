extension WorkBudgets {
    static let openAlbumFromPersonPageTurns = TurnException(
        interaction: .personAndWorkPages(.openAlbumFromPersonPage),
        turns: 4,
        reason:
            "the window lays out again at each step as the artist's page gives way to the album grid and the grid opens the album"
    )
}
