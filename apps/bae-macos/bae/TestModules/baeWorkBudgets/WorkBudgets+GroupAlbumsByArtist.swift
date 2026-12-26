extension WorkBudgets {
    static let groupAlbumsByArtistTurns = TurnException(
        interaction: .groupAlbumsByArtist,
        turns: 4,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
}
