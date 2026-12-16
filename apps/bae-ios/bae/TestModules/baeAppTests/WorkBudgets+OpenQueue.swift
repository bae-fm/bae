import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.openQueue`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let openQueueExceptions: [Exception] = exceptions(
        of: .openQueue,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosButton": [.body: 3],
                    "IosLibraryScreen": [.body: 2],
                    "IosQueueSection": [.body: 3],
                    "IosQueueSheet": [.body: 3],
                    "IosSheet": [.body: 4],
                    "IosTrackRow": [.body: 6],
                    "TrackRow": [.body: 6],
                ]
            ),
            (
                "the queue read fills the rows and their playback indicators",
                [
                    "TrackRowIndicators": [.body: 6]
                ]
            ),
        ]
    )
}
