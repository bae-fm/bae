import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.setVolume`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let setVolumeExceptions: [Exception] = exceptions(
        of: .setVolume,
        [
            (
                "the player makes its views as it opens or closes, and the playback reads that answer meanwhile run them again",
                [
                    "IosVolumeLine": [.body: 3]
                ]
            )
        ]
    )
}
