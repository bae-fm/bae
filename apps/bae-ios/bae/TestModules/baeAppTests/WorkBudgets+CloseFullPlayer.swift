import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.closeFullPlayer`.
extension WorkBudgets {
    static let closeFullPlayerTurns = TurnException(
        interaction: .closeFullPlayer,
        turns: 4,
        reason:
            "the player's card and the playback reads that answer meanwhile lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let closeFullPlayerExceptions: [Exception] = exceptions(
        of: .closeFullPlayer,
        [
            (
                "the player makes its views as it opens or closes, and the playback reads that answer meanwhile run them again",
                [
                    "Artwork": [.body: 6]
                ]
            )
        ]
    )
}
