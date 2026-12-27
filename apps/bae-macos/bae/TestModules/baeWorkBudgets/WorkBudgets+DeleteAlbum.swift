extension WorkBudgets {
    static let deleteAlbumTurns = TurnException(
        interaction: .libraryGrid(.deleteAlbum),
        turns: 5,
        reason:
            "The window lays out as the confirmation sheet closes and as the album list and its count change; repeats lay out in 4 or 5 turns."
    )
}
