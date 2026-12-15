import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromRecordingTurns = TurnException(
        interaction: .openAlbumFromRecording,
        turns: 8,
        reason:
            "the window lays out as the grid takes the page's place, scrolls to the album, opens its detail and reveals the track"
    )

    static let openAlbumFromRecordingExceptions = exceptions(
        of: .openAlbumFromRecording,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4],
                ]
            ),
            (
                "the grid draws as it takes the page's place, scrolls to the album and opens its detail",
                [
                    "MacAlbumGrid": [.body: 5],
                ]
            ),
        ]
    )
}
