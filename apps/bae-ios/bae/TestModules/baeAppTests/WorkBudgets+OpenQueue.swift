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
                    "AlbumGrid": [.body: 2],
                    "Artwork": [.body: 8],
                    "IosButton": [.body: 4],
                    "IosButtonLabel": [.body: 4],
                    "IosLibraryScreen": [.body: 3],
                    "IosQueueSection": [.body: 4],
                    "IosQueueSheet": [.body: 4],
                    "IosSheet": [.body: 6],
                    "IosTrackRow": [.body: 7],
                    "TrackRow": [.body: 7],
                ]
            )
        ]
    )
}
