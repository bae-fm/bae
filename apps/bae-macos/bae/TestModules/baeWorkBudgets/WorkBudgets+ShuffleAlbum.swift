import BaeKitViews

extension WorkBudgets {
    static let shuffleAlbumTurns = TurnException(
        interaction: .albumDetail(.shuffleAlbum),
        turns: 12,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays, with shuffle turned on; some runs split the steps over two turns more"
    )

    static let shuffleAlbumExceptions = exceptions(
        of: .albumDetail(.shuffleAlbum),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 7],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays, with shuffle turned on",
                [
                    "AlbumDetailView": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 8],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    // the picker marks the playing release with a speaker
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacNowPlayingBar": [.body: 4],
                    "MacNowPlayingBarContainer": [.body: 4],
                    "MacTrackColumns": [.body: 3],
                    "MacTransport": [.body: 2],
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
