extension WorkBudgets {
    static let switchAlbumDetailToAnotherRowTurns = TurnException(
        interaction: .albumDetail(.switchAlbumDetailToAnotherRow),
        turns: 6,
        reason:
            "The window lays out as the selection changes and as the new detail appears and takes its measured height."
    )
}
