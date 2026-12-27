import BaeKitViews

extension WorkBudgets {
    static let playAlbumTurns = TurnException(
        interaction: .albumDetail(.playAlbum),
        turns: 9,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays, and again as the album's track list marks the track in a turn of its own; some runs split the steps over two turns more"
    )

    static let playAlbumExceptions = exceptions(
        of: .albumDetail(.playAlbum),
        [
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 7],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacIconButton": [.body: 5],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    // the picker marks the playing release with a speaker
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacTransport": [.body: 2],
                    // a ceiling: the highest of the runs, whose counts differ
                    "PlaybackProgressView": [.body: 3],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "ShadowedFace": [.body: 3],
                ]
            ),
            (
                "the track column runs its body each time the track list hands it rows built from what plays",
                [
                    "VisibleTrackColumn": [.body: 2]
                ]
            ),
        ]
    )
}
