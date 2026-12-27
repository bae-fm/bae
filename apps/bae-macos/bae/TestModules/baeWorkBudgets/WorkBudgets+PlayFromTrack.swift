import BaeKitViews

extension WorkBudgets {
    static let playFromTrackTurns = TurnException(
        interaction: .albumDetail(.playFromTrack),
        turns: 8,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays; some runs split the steps over two turns more"
    )

    static let playFromTrackExceptions = exceptions(
        of: .albumDetail(.playFromTrack),
        [
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 7],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacIconButton": [.body: 4],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    // the picker marks the playing release with a speaker
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    "PlaybackProgressView": [.body: 2],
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
