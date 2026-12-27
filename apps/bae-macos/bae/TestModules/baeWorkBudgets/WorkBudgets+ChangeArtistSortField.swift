import BaeKitViews

extension WorkBudgets {
    static let changeArtistSortFieldTurns = TurnException(
        interaction: .libraryGrid(.changeArtistSortField),
        turns: 3,
        reason:
            "The window lays out as the chooser opens and closes and as the artist rows appear in the new order."
    )
}
