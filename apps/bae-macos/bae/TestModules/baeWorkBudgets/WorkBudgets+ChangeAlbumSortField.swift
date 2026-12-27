extension WorkBudgets {
    static let changeAlbumSortFieldTurns = TurnException(
        interaction: .libraryGrid(.changeAlbumSortField),
        turns: 6,
        reason:
            "The window lays out as the chooser opens and closes, as the sort changes and as the replacement list answers."
    )
}
