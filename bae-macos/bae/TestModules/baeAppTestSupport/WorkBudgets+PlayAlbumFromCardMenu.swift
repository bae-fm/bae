import BaeKitViews

extension WorkBudgets {
    static let playAlbumFromCardMenuTurns = TurnException(
        interaction: .playAlbumFromCardMenu,
        turns: 6,
        reason:
            "the window lays out as the menu closes, as playback starts, as the track's cover decodes and as the progress line takes the track's length"
    )
    static let playAlbumFromCardMenuExceptions = exceptions(
        of: .playAlbumFromCardMenu,
        [
            (
                "each cover shows its placeholder until its picture decodes, in the now playing bar and the queue",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the now playing bar draws as playback loads the track, again as it starts to play and as its line answers",
                [
                    "MacIconButton": [.body: 5],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTransport": [.body: 2],
                    "PlaybackProgressView": [.body: 2],
                ]
            ),
            (
                "the badge draws as the album's tracks join the queue and again as it goes",
                [
                    "QueueAddBadge": [.body: 3]
                ]
            ),
        ]
    )
}
