extension WorkBudgets {
    static let reverseAlbumSortTurns = TurnException(
        interaction: .libraryGrid(.reverseAlbumSort),
        turns: 4,
        reason:
            "The window lays out as the direction changes and as the replacement grid takes its count, rows and cover images."
    )
}
