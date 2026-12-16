import BaeKitViews

/// The exceptions to the default budgets for `.addTrackToPlaylist`.
extension WorkBudgets {
    static let addTrackToPlaylistTurns = TurnException(
        interaction: .addTrackToPlaylist,
        turns: 3,
        reason:
            "the choice sends the write, the sheet closes and the playlists' reads answer again, each laying the window out in a turn of its own"
    )

}
