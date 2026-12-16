import BaeKitViews

/// The exceptions to the default budgets for `.renamePlaylist`.
extension WorkBudgets {
    static let renamePlaylistTurns = TurnException(
        interaction: .renamePlaylist,
        turns: 9,
        reason:
            "Done sends the rename and closes the sheet, and the page's head read and entries read answer the renamed playlist, each laying the window out in a turn of its own"
    )

}
