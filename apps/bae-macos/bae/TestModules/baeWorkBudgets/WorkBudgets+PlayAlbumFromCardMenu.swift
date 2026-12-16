import BaeKitViews

extension WorkBudgets {
    static let playAlbumFromCardMenuTurns = TurnException(
        interaction: .playAlbumFromCardMenu,
        turns: 3,
        reason:
            "The window lays out as playback shows the track and as the now playing bar receives its cover."
    )
    static let playAlbumFromCardMenuExceptions = exceptions(
        of: .playAlbumFromCardMenu,
        [
            (
                "The artwork draws its placeholder and draws again after decoding the cover.",
                [
                    "Artwork": [.body: 2]
                ]
            )
        ]
    )
}
