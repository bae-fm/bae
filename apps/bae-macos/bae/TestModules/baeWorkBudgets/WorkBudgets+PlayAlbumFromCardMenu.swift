import BaeKitViews

extension WorkBudgets {
    static let playAlbumFromCardMenuTurns = TurnException(
        interaction: .libraryGrid(.playAlbumFromCardMenu),
        turns: 3,
        reason:
            "The window lays out as playback shows the track and as the now playing bar receives its cover."
    )
}
