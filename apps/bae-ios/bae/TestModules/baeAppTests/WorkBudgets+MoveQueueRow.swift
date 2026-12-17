import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.moveQueueRow`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let moveQueueRowExceptions: [Exception] = exceptions(
        of: .moveQueueRow,
        [
            (
                "the lifted row and the move run the lane's rows and its sheet again",
                [
                    "IosButton": [.body: 5],
                    "IosQueueSection": [.body: 5],
                    "IosQueueSheet": [.body: 3],
                    "IosSheet": [.body: 3],
                ]
            ),
            (
                "the drop changes three rows and the write removes the highlight from the track that moved",
                [
                    "IosTrackMenuItems": [.body: 4],
                    "IosTrackRow": [.body: 4],
                    "QueuedTrack": [.body: 4],
                    "TrackRow": [.body: 4],
                ]
            ),
        ]
    )
}
