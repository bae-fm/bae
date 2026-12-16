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
                    "CastRefusalAlertContainer": [.body: 2],
                    "IosFullPlayerScreen": [.body: 2],
                ]
            ),
            (
                "the playlist permission read answers as the track menu host opens",
                [
                    "IosTrackMenuLayer": [.body: 2],
                    "LiveReadContainer": [.body: 2],
                    "TrackMenuHost": [.body: 2],
                ]
            ),
        ]
    )
}
