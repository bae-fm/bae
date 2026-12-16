import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromRecordingTurns = TurnException(
        interaction: .openAlbumFromRecording,
        turns: 8,
        reason:
            "the window lays out as the album's page takes the work's place in the grid and as each cover and read answers"
    )

    static let openAlbumFromRecordingExceptions = exceptions(
        of: .openAlbumFromRecording,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the grid draws as it replaces the work's page and as it adds the album detail",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
        ]
    )
}
