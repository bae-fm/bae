extension WorkBudgets {
    static let shuffleAlbumTurns = TurnException(
        interaction: .shuffleAlbum,
        turns: 4,
        reason: "The options menu closes before playback changes the track rows and mini player."
    )
}
