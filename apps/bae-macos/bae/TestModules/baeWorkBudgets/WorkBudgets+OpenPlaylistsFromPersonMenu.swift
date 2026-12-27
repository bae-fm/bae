import BaeKitViews

extension WorkBudgets {
    static let openPlaylistsFromPersonMenuTurns = TurnException(
        interaction: .mainWindow(.openPlaylistsFromPersonMenu),
        turns: 3,
        reason:
            "the menu closes, the side pane opens beside the albums, and its list lays out"
    )
}
