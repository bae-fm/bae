import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openFullPlayer`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openFullPlayerExceptions: [Exception] = exceptions(
        of: .openFullPlayer,
        [
            (
                "the player makes its views as it opens or closes, and the playback reads that answer meanwhile run them again",
                [
                    "Artwork": [.body: 3],
                    "CastRefusalAlertContainer": [.body: 3],
                    "IosFullPlayerScreen": [.body: 3],
                ]
            )
        ]
    )
}
