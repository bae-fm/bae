extension WorkBudgets {
    static let askToDeleteAlbumOnIphoneTurns = TurnException(
        interaction: .askToDeleteAlbumOnIphone,
        turns: 3,
        reason:
            "Closing Album options and presenting the deletion question lay out the page in separate turns."
    )
}
