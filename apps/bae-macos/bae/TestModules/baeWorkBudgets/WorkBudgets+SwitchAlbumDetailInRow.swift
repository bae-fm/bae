extension WorkBudgets {
    static let switchAlbumDetailInRowTurns = TurnException(
        interaction: .albumDetail(.switchAlbumDetailInRow),
        turns: 5,
        reason:
            "The window lays out as the selection changes and as the new detail appears and takes its measured height."
    )
}
